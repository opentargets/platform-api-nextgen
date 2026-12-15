# Bibliography suggestion benchmarks

This directory contains a baseline for investigating bibliography suggestions
that lead to no shared publications, as described in
[issue #4675](https://github.com/opentargets/issues/issues/4675). The capture script
records suggestions, checks how many publications mention each suggestion
together with every selected entity, and measures request times.

## Review the 26.12 results

Both reports include ranked tables, shared-paper counts and request times.
They compare the [26.12.0 baseline](26.12-before/summary.txt) with the local
26.12.1-dev build on the same dataset.

- [19 fixed selections at 0.5](26.12-after/comparison.md) compares the same
  inputs, including date filters and the original five PCSK9 selections.
- [Fresh PCSK9 chain at 0.3](26.12-pcsk9-0.3/comparison.md) follows the first
  selectable suggestion five times and shows where the two paths diverge.

## Requirements

Run commands from the repository root with Python 3, curl, and Git installed.
The selected GraphQL API must be running and connected to its data services.
Requests are read-only and run sequentially.

Use a new output directory for each run. The script refuses to reuse a directory
that already contains a capture manifest.

## Capture suggestions

To capture the local API:

```bash
python3 scripts/capture-bibliography-baseline.py \
  --endpoint http://localhost:8080/graphql \
  --output benchmarks/bibliography/local-run
```

The script reads the 14 scenarios in [cases.json](cases.json), then follows the
first selectable PCSK9 suggestion for up to five additional selections. Each
selection includes the previously selected entities. A custom case file must
include a case named `pcsk9_all` to use this sequence; pass `--chain-depth 0` to
run only the cases in the file.

Without `--endpoint`, requests go to
`https://api.platform.opentargets.xyz/api/v4/graphql`.

## Compare the same selections

Replay the saved baseline inputs against the local API:

```bash
python3 scripts/capture-bibliography-baseline.py \
  --endpoint http://localhost:8080/graphql \
  --cases benchmarks/bibliography/26.12-before/cases.json \
  --chain-depth 0 \
  --output benchmarks/bibliography/comparison-same-selections
```

The saved case file includes all 19 selections. `--chain-depth 0` prevents the
script from adding another sequence based on the local API's suggestions. This
keeps the inputs fixed when comparing suggestion order, shared-paper counts,
and response times.

Compare `summary.txt` or `results.json` in the two output directories. Keep the
dataset, threshold, and requested size the same when comparing implementations.
For timing comparisons, use equivalent network and deployment conditions: a
local request and a request to the public API include different network costs.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `--threshold` | `0.5` | Minimum cosine similarity requested from the API. |
| `--size` | `15` | Number of API suggestion rows requested per case. |
| `--samples` | `5` | Requests with distinct bodies for each case. |
| `--repeat-samples` | `5` | Repetitions of the final distinct request. |
| `--chain-depth` | `5` | Maximum additional PCSK9 selections; `0` disables them. |
| `--delay` | `0.15` | Pause between requests, in seconds. |

Use `python3 scripts/capture-bibliography-baseline.py --help` for all arguments.

## Output files

| File | Contents |
| --- | --- |
| `summary.txt` | Overview of each case and its complete suggestion list. |
| `results.json` | Labels, scores, shared-paper counts, timing samples, and consistency checks. |
| `requests.jsonl` | Exact GraphQL requests and responses, transport timings, and request failures. |
| `cases.json` | Inputs for every completed case, including generated PCSK9 selections. |
| `manifest.json` | Endpoint, versions, timestamps, settings, collector hash, local Git revision, and run status. |
| `schema.json` | Suggestion response fields and entity field arguments used to detect support for dates and shared counts. |

The script saves each completed case as it runs. Check the manifest's `status`
before treating an output directory as a complete capture. Its `script_sha256`
identifies the script contents at capture time, and its Git revision identifies
the local checkout. The deployed source revision is not reported by the API.

The saved runs include `validation.json` for checks performed after capture.
The two local runs also include `comparison.md` and `comparison.json`.
These three files are separate from the capture script's output.

## Read the results

**Shared-paper counts** come from `literatureOcurrences`, requiring the page
entity, all selected IDs, and the candidate in the same publication. Date ranges
apply to these publication checks. The script inspects the endpoint's schema
and also sends the dates to `similarEntities` when supported. It requests
`sharedPublicationCount` when available and compares it with the independent
publication count. The manifest records which features were used. Older APIs
remain usable; the saved baseline predates both features.

The current API takes up to 300 candidates after category, similarity, and
selected-entity filtering. It removes candidates without shared papers in the
date range, ranks the rest by `score × log(1 + sharedPublicationCount)`, and then
applies pagination. `score` remains cosine similarity, so scores alone need not
be descending. The page's `count` is the number of surviving candidates, not
the number of papers.

**Selectable suggestions** exclude the page entity, previously selected entities,
and entries whose entity object is missing. Raw API rows remain in the results,
so a request for 15 rows can produce fewer than 15 selectable chips.

**Consistency checks** record whether repeated requests return the same results,
whether a sampled publication contains every required entity, and whether each
candidate's shared-paper count is at most the current selection's paper count.
When API shared counts are available, also check that
`reported_shared_counts_match_publications`, `reported_shared_counts_positive`,
and `hybrid_ranking_descending` are all `true`. These are `null` on older APIs.
The summary includes these checks; `results.json` retains each returned count
alongside its independent check. Empty pages pass these checks vacuously, so
also review the number of returned suggestions.

**Request times** include the root entity, suggestions, and label resolution.
Publication-count requests are timed separately. Each curl invocation opens a
new connection; its elapsed time includes DNS, connection setup, TLS where
applicable, server work, and response transfer.

Distinct request bodies use unique GraphQL aliases, which change the response
cache key in this repository's server implementation. Identical request bodies
can reuse cached responses. Cache hits are not observable in the captured API
responses, and database caches are not cleared. These small sequential samples
describe observed latency; they do not establish p95 latency or performance
under concurrent load.
