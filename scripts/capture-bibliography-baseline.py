#!/usr/bin/env python3
"""Capture bibliography suggestions, shared-paper counts, and request timings."""

import argparse
import datetime as dt
import hashlib
import json
import math
import pathlib
import statistics
import subprocess
import tempfile
import time
import uuid


REPO = pathlib.Path(__file__).resolve().parents[1]
ENDPOINT = "https://api.platform.opentargets.xyz/api/v4/graphql"
ROOT_ARGS = {"target": "ensemblId", "disease": "efoId", "drug": "chemblId"}
META_FIELDS = "name product apiVersion { year month revision } dataVersion { year month revision } dataNamespace"
DATE_ARGUMENTS = ("startYear", "startMonth", "endYear", "endMonth")


def now():
    """Return the current UTC time as an ISO 8601 string."""
    return dt.datetime.now(dt.timezone.utc).isoformat()


def save_json(path, value):
    """Write indented JSON with a trailing newline.

    Args:
        path: Path to the output file.
        value: JSON-serializable value to write.
    """
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def git(*args):
    """Run a Git command in the repository root.

    Args:
        *args: Arguments to pass to Git.

    Returns:
        Standard output with leading and trailing whitespace removed.

    Raises:
        subprocess.CalledProcessError: The Git command exits unsuccessfully.
    """
    return subprocess.check_output(["git", *args], cwd=REPO, text=True).strip()


def timing_summary(samples):
    """Summarize a nonempty set of request timings.

    Args:
        samples: Timing dictionaries containing a ``total_ms`` value.

    Returns:
        A dictionary with the sample count and median, minimum, and maximum
        durations in milliseconds.

    Raises:
        statistics.StatisticsError: No samples are supplied.
    """
    values = [s["total_ms"] for s in samples]
    return {"samples": len(values), "median_ms": round(statistics.median(values), 3),
            "min_ms": min(values), "max_ms": max(values)}


class Capture:
    """Collect API responses and persist a reproducible bibliography snapshot."""

    def __init__(self, args):
        """Initialize capture state and write the starting manifest.

        Args:
            args: Parsed command-line arguments, including the endpoint,
                output directory, case file, and sampling settings.

        Raises:
            SystemExit: The output directory already contains a manifest.
        """
        self.args = args
        self.out = args.output.resolve()
        self.out.mkdir(parents=True, exist_ok=True)
        if (self.out / "manifest.json").exists():
            raise SystemExit("Output already contains a capture; choose a new directory.")
        self.sequence = 0
        self.results = []
        self.supports_suggestion_dates = False
        self.supports_shared_counts = False
        self.manifest = {
            "started_at_utc": now(), "status": "running", "endpoint": args.endpoint,
            "local_git_commit": git("rev-parse", "HEAD"),
            "local_git_status": git("status", "--short"),
            "deployed_git_commit": None,
            "script_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
            "settings": {"threshold": args.threshold, "size": args.size,
                         "fresh_body_samples": args.samples, "identical_body_samples": args.repeat_samples,
                         "chain_depth": args.chain_depth, "delay_seconds": args.delay,
                         "date_arguments_sent_to_similar_entities": False,
                         "shared_publication_count_requested": False},
            "timing_method": {
                "measurement": "curl time_total: DNS, connection, TLS, server work and response transfer; milliseconds",
                "fresh_body": "Unique root aliases change the normalized request/cache key in the inspected local cache implementation. Deployed cache misses are not observable or guaranteed.",
                "identical_body": "Repeat the exact last fresh-body payload; may be served from a response cache.",
                "connections": "One curl process and new connection per request; no automatic retries.",
                "limitations": "Small sequential sample, not a p95/load benchmark or cold-database measurement. Database caches are not cleared. Shared-count verification requests are timed separately.",
            },
            "dataset_note": "Same reported release is necessary but does not prove immutable data. Keep this snapshot and compare against the same dataset/deployment conditions.",
            "request_log": "requests.jsonl", "cases_file": "cases.json",
        }
        save_json(self.out / "manifest.json", self.manifest)

    def request(self, operation, query, variables, purpose):
        """Send a GraphQL request and log its response and transport timings.

        Requests run sequentially through curl, with the configured delay
        between calls. The request log includes HTTP and GraphQL failures.

        Args:
            operation: Name of the GraphQL operation to execute.
            query: GraphQL document containing the operation.
            variables: JSON-serializable GraphQL variable values.
            purpose: Description identifying the request in the capture log.

        Returns:
            A tuple containing the response's data object and a dictionary
            with the request sequence number and durations in milliseconds.

        Raises:
            RuntimeError: curl fails, the HTTP status is not 200, or the
                response contains GraphQL errors or lacks a data field.
        """
        self.sequence += 1
        payload = {"operationName": operation, "query": query, "variables": variables}
        record = {"sequence": self.sequence, "started_at_utc": now(), "purpose": purpose,
                  "request": payload}
        with tempfile.TemporaryDirectory(prefix="bibliography-capture-") as temporary:
            body = pathlib.Path(temporary) / "response.json"
            headers = pathlib.Path(temporary) / "headers.txt"
            command = ["curl", "--silent", "--show-error", "--compressed", "--max-time", "90",
                       "--connect-timeout", "15", "--header", "Content-Type: application/json",
                       "--output", str(body), "--dump-header", str(headers), "--write-out", "%{json}",
                       "--data-binary", "@-", self.args.endpoint]
            started = time.perf_counter()
            completed = subprocess.run(command, input=json.dumps(payload), text=True, capture_output=True)
            record["wall_ms"] = round((time.perf_counter() - started) * 1000, 3)
            record["curl_exit_code"] = completed.returncode
            record["stderr"] = completed.stderr
            transport = json.loads(completed.stdout) if completed.stdout else {}
            record["transport"] = {key: transport.get(key) for key in (
                "http_code", "time_total", "time_starttransfer", "time_namelookup", "time_connect",
                "time_appconnect", "size_download", "remote_ip", "http_version")}
            record["total_ms"] = round((transport.get("time_total") or 0) * 1000, 3)
            record["response_headers"] = {}
            if headers.exists():
                for line in headers.read_text().splitlines():
                    key, sep, value = line.partition(":")
                    if sep and key.lower() in {"date", "server", "age", "x-cache", "content-type", "cache-control", "via"}:
                        record["response_headers"][key.lower()] = value.strip()
            raw = body.read_text() if body.exists() else ""
            try:
                record["response"] = json.loads(raw)
            except json.JSONDecodeError:
                record["response_text"] = raw
            with (self.out / "requests.jsonl").open("a") as log:
                log.write(json.dumps(record, ensure_ascii=False) + "\n")
        time.sleep(self.args.delay)
        response = record.get("response", {})
        if completed.returncode or transport.get("http_code") != 200 or response.get("errors") or "data" not in response:
            raise RuntimeError(f"Request {self.sequence} failed ({purpose}): {completed.stderr or response or raw}")
        timing = {"request_sequence": self.sequence, "total_ms": record["total_ms"],
                  "wall_ms": record["wall_ms"]}
        return response["data"], timing

    def metadata(self, phase):
        """Fetch API and dataset metadata using a unique query alias.

        Args:
            phase: Label identifying when the metadata is being collected.

        Returns:
            A dictionary containing the reported metadata and request timing.
        """
        alias = "meta_" + uuid.uuid4().hex
        data, timing = self.request("BibliographyBaselineMetadata",
            f"query BibliographyBaselineMetadata {{ {alias}: meta {{ {META_FIELDS} }} }}", {}, phase)
        return {"value": data[alias], "timing": timing}

    def suggestions(self, case):
        """Sample suggestions with distinct and repeated request bodies.

        Distinct bodies use unique root aliases. Repeated samples reuse the
        final distinct request. Publication date filters and shared counts are
        included when the endpoint schema supports them.

        Args:
            case: Case dictionary identifying the page entity, selected IDs,
                requested entity categories, and publication date filters.

        Returns:
            A tuple containing the first entity response and a dictionary of
            timing samples, summaries, and response equality across samples.

        Raises:
            RuntimeError: The API cannot resolve the page entity or a request
                fails.
        """
        root = case["entity_type"]
        label = "approvedSymbol" if root == "target" else "name"
        variables = {"id": case["entity_id"], "ids": case["additional_ids"],
                     "categories": case["categories"], "threshold": self.args.threshold, "size": self.args.size}
        date_declarations = date_arguments = ""
        if self.supports_suggestion_dates:
            variables.update({name: case["date_filters"].get(name) for name in DATE_ARGUMENTS})
            date_declarations = "".join(f", ${name}: Int" for name in DATE_ARGUMENTS)
            date_arguments = "".join(f", {name}: ${name}" for name in DATE_ARGUMENTS)
        template = """query BibliographyBaselineSuggestions($id: String!, $ids: [String!], $categories: [String!], $threshold: Float!, $size: Int! DATE_DECLARATIONS) {
          ROOT_ALIAS: ROOT(ROOT_ARG: $id) {
            id LABEL
            similarEntities(additionalIds: $ids, entityNames: $categories, threshold: $threshold, page: {index: 0, size: $size} DATE_ARGUMENTS) {
              count rows { id category score SHARED_COUNT object { __typename ... on Target { id approvedSymbol } ... on Disease { id name } ... on Drug { id name } } }
            }
          }
        }""".replace("ROOT_ARG", ROOT_ARGS[root]).replace("ROOT(", root + "(").replace("LABEL", label)
        template = (template.replace("DATE_DECLARATIONS", date_declarations)
                    .replace("DATE_ARGUMENTS", date_arguments)
                    .replace("SHARED_COUNT", "sharedPublicationCount" if self.supports_shared_counts else ""))
        fresh, repeated, observed = [], [], []
        for index in range(self.args.samples):
            alias = "entity_" + uuid.uuid4().hex
            query = template.replace("ROOT_ALIAS", alias)
            data, timing = self.request("BibliographyBaselineSuggestions", query, variables,
                                       f"{case['case_id']}: fresh_body {index + 1}")
            fresh.append(timing)
            observed.append(data[alias])
        for index in range(self.args.repeat_samples):
            data, timing = self.request("BibliographyBaselineSuggestions", query, variables,
                                       f"{case['case_id']}: identical_body {index + 1}")
            repeated.append(timing)
            observed.append(data[alias])
        if observed[0] is None:
            raise RuntimeError(f"Missing root entity for {case['case_id']}")
        stable = all(item == observed[0] for item in observed)
        return observed[0], {"fresh_body": fresh, "identical_body": repeated,
            "fresh_body_summary": timing_summary(fresh), "identical_body_summary": timing_summary(repeated),
            "responses_identical": stable}

    def intersections(self, case, candidate_ids):
        """Count publications shared with the selection and each candidate.

        Each literatureOcurrences lookup requires the page entity and every
        selected ID, with the candidate added when present. The case's date
        filters apply to all lookups, which run in batches of up to four.

        Args:
            case: Case dictionary containing the page entity, selected IDs,
                and optional publication date bounds.
            candidate_ids: Entity IDs to check against the selection.

        Returns:
            A tuple of lookup results and batch timings. Results are keyed by
            candidate ID, with ``selection`` holding the count before adding
            a candidate. Each result includes a count, a sampled publication,
            and whether that sample contains every required entity ID.
        """
        lookups = [("selection", case["additional_ids"])] + [
            (candidate, case["additional_ids"] + [candidate]) for candidate in candidate_ids]
        results, timings = {}, []
        for start in range(0, len(lookups), 4):
            batch = lookups[start:start + 4]
            declarations = ["$id: String!", "$startYear: Int", "$startMonth: Int", "$endYear: Int", "$endMonth: Int"]
            variables = {"id": case["entity_id"], "startYear": None, "startMonth": None,
                         "endYear": None, "endMonth": None, **case["date_filters"]}
            fields = []
            for index, (_, ids) in enumerate(batch):
                declarations.append(f"$ids{index}: [String!]")
                variables[f"ids{index}"] = ids
                fields.append(f"p{index}: literatureOcurrences(additionalIds: $ids{index}, startYear: $startYear, startMonth: $startMonth, endYear: $endYear, endMonth: $endMonth, page: {{index: 0, size: 1}}) {{ count rows {{ pmid relevances {{ id }} }} }}")
            root = case["entity_type"]
            alias = "entity_" + uuid.uuid4().hex
            query = ("query BibliographyBaselineCounts(" + ", ".join(declarations) + ") { "
                     + f"{alias}: {root}({ROOT_ARGS[root]}: $id) {{ " + " ".join(fields) + " } }")
            data, timing = self.request("BibliographyBaselineCounts", query, variables,
                                       f"{case['case_id']}: intersection batch {start // 4 + 1}")
            timings.append(timing)
            for index, (key, ids) in enumerate(batch):
                value = data[alias][f"p{index}"]
                required = set(ids) | {case["entity_id"]}
                sample_ids = {x["id"] for row in value["rows"] for x in row["relevances"]}
                results[key] = {"count": value["count"], "sample": value["rows"],
                                "sample_contains_all_required_ids": required <= sample_ids if value["count"] else None}
        return results, timings

    def capture_case(self, case):
        """Capture one case and save the results collected so far.

        Raw suggestions are retained alongside their widget selectability,
        independent shared-paper counts, and consistency checks. This updates
        results.json, the replay case file, and the readable summary.

        Args:
            case: Case dictionary defining the entity selection, categories,
                and publication date filters.

        Returns:
            The captured case result, including suggestions, counts, timings,
            and consistency check outcomes.
        """
        entity, timings = self.suggestions(case)
        suggestions = entity["similarEntities"]
        selected = {case["entity_id"], *case["additional_ids"]}
        counts, count_timings = self.intersections(case, [row["id"] for row in suggestions["rows"]])
        rows, visible_rank = [], 0
        for rank, row in enumerate(suggestions["rows"], 1):
            obj = row["object"]
            visible = obj is not None and row["id"] not in selected
            visible_rank += int(visible)
            rows.append({"api_rank": rank, "visible_rank": visible_rank if visible else None,
                         "id": row["id"], "category": row["category"], "score": row["score"],
                         "label": (obj.get("approvedSymbol") or obj.get("name")) if obj else row["id"],
                         "object": obj, "selectable_in_widget": visible,
                         "hidden_reason": "missing_object_disabled" if obj is None else "already_selected" if not visible else None,
                         "shared_publication_count": counts[row["id"]]["count"],
                         "reported_shared_publication_count": row.get("sharedPublicationCount"),
                         "sample": counts[row["id"]]["sample"],
                         "sample_contains_all_required_ids": counts[row["id"]]["sample_contains_all_required_ids"]})
        visible_rows = [row for row in rows if row["selectable_in_widget"]]
        ranking_scores = [row["score"] * math.log1p(row["reported_shared_publication_count"])
                          for row in rows] if self.supports_shared_counts else []
        result = {"case": case, "actual_entity_label": entity.get("approvedSymbol") or entity.get("name"),
                  "captured_at_utc": now(), "similarity_page_count": suggestions["count"],
                  "returned_rows": len(rows), "selectable_rows": len(visible_rows),
                  "current_publication_count": counts["selection"]["count"],
                  "zero_shared_selectable_rows": sum(row["shared_publication_count"] == 0 for row in visible_rows),
                  "under_ten_shared_selectable_rows": sum(row["shared_publication_count"] < 10 for row in visible_rows),
                  "rows": rows, "suggestion_timings": timings,
                  "intersection_timings": count_timings,
                  "intersection_sample_checks_passed": all(value["sample_contains_all_required_ids"] is not False for value in counts.values()),
                  "intersection_counts_do_not_exceed_selection": all(row["shared_publication_count"] <= counts["selection"]["count"] for row in rows),
                  "dates_applied_to_suggestions": self.supports_suggestion_dates,
                  "reported_shared_counts_match_publications": all(
                      row["reported_shared_publication_count"] == row["shared_publication_count"]
                      for row in rows) if self.supports_shared_counts else None,
                  "reported_shared_counts_positive": all(
                      row["reported_shared_publication_count"] > 0
                      for row in rows) if self.supports_shared_counts else None,
                  "hybrid_ranking_descending": all(
                      left >= right for left, right in zip(ranking_scores, ranking_scores[1:])
                  ) if self.supports_shared_counts else None}
        self.results.append(result)
        save_json(self.out / "results.json", self.results)
        save_json(self.out / "cases.json", [result["case"] for result in self.results])
        self.write_summary()
        print(f"{case['case_id']}: {len(visible_rows)} selectable, {result['zero_shared_selectable_rows']} zero-paper, selection={result['current_publication_count']}, fresh median={timings['fresh_body_summary']['median_ms']} ms", flush=True)
        return result

    def write_summary(self):
        """Write a readable overview and suggestion lists for captured cases."""
        lines = ["Bibliography baseline", f"Endpoint: {self.args.endpoint}",
                 f"Status: {self.manifest['status']}",
                 "API/data: " + json.dumps(self.manifest.get("metadata_start", {}).get("value", {})),
                 "Threshold: " + str(self.args.threshold) + "; requested rows: " + str(self.args.size),
                 "Fresh-body timings change a root alias; cache misses cannot be verified remotely.",
                 "Identical-body timings may hit the response cache. New connections include network/TLS time.",
                 "Counts are independently checked through literatureOcurrences using the case's date filters.",
                 "Date arguments sent to similarEntities: " + str(self.supports_suggestion_dates),
                 "API sharedPublicationCount requested: " + str(self.supports_shared_counts),
                 "Selectable suggestions exclude selected entities and missing objects.",
                 "Small sequential timing sample; no p95, cold-database, or load-test claim.", "",
                 "Case | selection papers | returned/selectable | zero/<10 selectable | fresh median ms | repeat median ms"]
        for result in self.results:
            timing = result["suggestion_timings"]
            lines.append(f"{result['case']['case_id']} | {result['current_publication_count']} | {result['returned_rows']}/{result['selectable_rows']} | {result['zero_shared_selectable_rows']}/{result['under_ten_shared_selectable_rows']} | {timing['fresh_body_summary']['median_ms']} | {timing['identical_body_summary']['median_ms']}")
        for result in self.results:
            lines.extend(["", result["case"]["case_id"], "Selection/date filters: " + json.dumps(result["case"]),
                          "API counts match publications: " + str(result["reported_shared_counts_match_publications"]),
                          "API counts positive: " + str(result["reported_shared_counts_positive"])
                          + "; hybrid ranking descending: " + str(result["hybrid_ranking_descending"]),
                          "API rank | visible rank | label | entity ID | similarity | checked shared papers | API shared papers"])
            for row in result["rows"]:
                lines.append(f"{row['api_rank']} | {row['visible_rank'] or '-'} | {row['label']} | {row['id']} | {row['score']:.6f} | {row['shared_publication_count']} | {row['reported_shared_publication_count']}")
        (self.out / "summary.txt").write_text("\n".join(lines) + "\n")

    def run(self):
        """Capture configured cases and optional successive PCSK9 selections.

        Collect metadata before and after the run and save the response schema.
        Each additional PCSK9 case selects the first selectable suggestion from
        the preceding result. A positive chain depth requires a ``pcsk9_all``
        input case. The final manifest records completion or failure, and
        completed cases remain available if a later request fails.

        Raises:
            RuntimeError: An API request fails or a page entity is missing.
            StopIteration: A positive chain depth is requested without a
                ``pcsk9_all`` input case.
        """
        try:
            self.manifest["metadata_start"] = self.metadata("metadata_start")
            save_json(self.out / "manifest.json", self.manifest)
            schema, _ = self.request("BibliographyBaselineSchema", """query BibliographyBaselineSchema {
              similarity: __type(name: "Similarity") { name fields { name description type { kind name ofType { kind name } } } }
              page: __type(name: "SimilarEntityPage") { name fields { name description type { kind name ofType { kind name } } } }
              target: __type(name: "Target") { fields { name args { name } } }
              disease: __type(name: "Disease") { fields { name args { name } } }
              drug: __type(name: "Drug") { fields { name args { name } } }
            }""", {}, "schema_snapshot")
            save_json(self.out / "schema.json", schema)
            self.supports_suggestion_dates = all(
                any(field["name"] == "similarEntities"
                    and set(DATE_ARGUMENTS) <= {arg["name"] for arg in field["args"]}
                    for field in schema[root]["fields"])
                for root in ROOT_ARGS)
            self.supports_shared_counts = any(
                field["name"] == "sharedPublicationCount" for field in schema["similarity"]["fields"])
            self.manifest["settings"].update({
                "date_arguments_sent_to_similar_entities": self.supports_suggestion_dates,
                "shared_publication_count_requested": self.supports_shared_counts})
            cases = json.loads(self.args.cases.read_text())
            self.manifest["input_cases"] = cases
            save_json(self.out / "manifest.json", self.manifest)
            for case in cases:
                self.capture_case(case)
            if self.args.chain_depth:
                previous = next(result for result in self.results if result["case"]["case_id"] == "pcsk9_all")
                for step in range(1, self.args.chain_depth + 1):
                    selectable = [row for row in previous["rows"] if row["selectable_in_widget"]]
                    if not selectable:
                        break
                    selected_chip = selectable[0]
                    case = {**previous["case"], "case_id": f"pcsk9_chain_{step}",
                            "additional_ids": previous["case"]["additional_ids"] + [selected_chip["id"]],
                            "chain_step": step, "selected_chip": {"id": selected_chip["id"], "label": selected_chip["label"]},
                            "previous_case_id": previous["case"]["case_id"]}
                    previous = self.capture_case(case)
            self.manifest["metadata_end"] = self.metadata("metadata_end")
            self.manifest["metadata_unchanged"] = self.manifest["metadata_start"]["value"] == self.manifest["metadata_end"]["value"]
            self.manifest["status"] = "complete" if self.manifest["metadata_unchanged"] else "complete_metadata_changed"
        except Exception as error:
            self.manifest["status"] = "failed"
            self.manifest["error"] = str(error)
            raise
        finally:
            self.manifest["finished_at_utc"] = now()
            self.manifest["request_count"] = self.sequence
            self.manifest["completed_cases"] = len(self.results)
            save_json(self.out / "manifest.json", self.manifest)
            self.write_summary()


def main():
    """Parse command-line arguments and run a bibliography capture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--endpoint", default=ENDPOINT)
    parser.add_argument("--cases", type=pathlib.Path, default=REPO / "benchmarks/bibliography/cases.json")
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--threshold", type=float, default=0.5)
    parser.add_argument("--size", type=int, default=15)
    parser.add_argument("--samples", type=int, default=5)
    parser.add_argument("--repeat-samples", type=int, default=5)
    parser.add_argument("--chain-depth", type=int, default=5,
                        help="Use 0 with a previous capture's cases.json to replay exactly the same selections.")
    parser.add_argument("--delay", type=float, default=0.15)
    args = parser.parse_args()
    if min(args.samples, args.repeat_samples, args.size) < 1 or args.chain_depth < 0 or args.delay < 0:
        parser.error("samples and size must be positive; depth and delay must be nonnegative")
    Capture(args).run()


if __name__ == "__main__":
    main()
