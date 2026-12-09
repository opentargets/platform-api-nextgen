use std::collections::HashMap;

use async_graphql::{
    ComplexObject, Context, Enum, SimpleObject, Union,
    dataloader::{DataLoader, Loader},
};
use clickhouse::{Row, query::Query};
use derive_more::From;
use serde::Deserialize;

use crate::{
    datasource::clickhouse::ClickHouse,
    entity::{
        disease::{Disease, load_disease},
        drug::{Drug, load_drug},
        publication::PublicationDateRange,
        target::{Target, load_target},
    },
    query::paginate::{Page, Paged},
};

// ---- models ----

/// Entity category this similarity refers to (`Target`, `Disease` or `Drug`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Enum)]
#[serde(try_from = "String")]
pub enum Category {
    /// The similarity refers to a `Target` entity.
    Target,
    /// The similarity refers to a `Disease` entity.
    Disease,
    /// The similarity refers to a `Drug` entity.
    Drug,
}

/// The union of `Target`, `Disease` and `Drug` entities.
#[derive(Union)]
#[allow(clippy::large_enum_variant)]
pub enum SimilarityUnion {
    /// The similarity refers to a `Target` entity.
    Target(Target),
    /// The similarity refers to a `Drug` entity.
    Drug(Drug),
    /// The similarity refers to a `Disease` entity.
    Disease(Disease),
}

impl TryFrom<String> for Category {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "target" => Ok(Self::Target),
            "drug" => Ok(Self::Drug),
            "disease" => Ok(Self::Disease),
            _ => Err(format!("unknown category: {s}")),
        }
    }
}

/// Semantic similarity score between labels, used to suggest related entities.
#[derive(Debug, Clone, Deserialize, SimpleObject)]
#[serde(rename_all = "camelCase")]
#[graphql(complex)]
pub struct Similarity {
    /// Entity category this similarity refers to (`Target`, `Disease` or `Drug`).
    category: Category,
    /// Identifier of the similar entity (e.g., Ensembl, EFO, ChEMBL ID).
    #[graphql(name = "id")]
    word: String,
    /// Similarity score between this entity and the query label. Scores are normalised between 0
    /// and 1; higher scores indicate more similar entities.
    #[graphql(name = "score")]
    #[allow(clippy::struct_field_names)]
    similarity: f64,
    /// Distinct publications mentioning this entity and every selected entity within the
    /// requested date range. Returned suggestions always have at least one shared publication.
    shared_publication_count: u64,
}

#[derive(Debug, Clone, Row, Deserialize, SimpleObject)]
#[serde(rename_all = "camelCase")]
pub struct SimilarEntityRow {
    id_idx: u64,
    total: u64,
    pub similarities: Vec<Similarity>,
}

// ---- loaders ----

const CANDIDATE_LIMIT: u32 = 300;
const QUERY: &str = r"
    WITH
        arrayDistinct(?) AS ids,
        ? AS id,
        CAST(?, 'Array(String)') AS entities,
        ? AS threshold,
        ? AS key_idx,
        (?, ?) AS start_date,
        (?, ?) AS end_date,
        (SELECT sumForEach(vector) FROM ml_w2v PREWHERE word IN ids) AS vv,
        (SELECT count() FROM ml_w2v PREWHERE word = id) AS total,
        sqrt(arraySum(x -> x * x, vv)) AS vvnorm,

        -- 1. Keep the fixed pool of unselected, semantically similar candidates.
        candidates AS (
            SELECT
                category,
                word,
                if(
                    vvnorm != 0 AND norm != 0,
                    arraySum(x -> x.1 * x.2, arrayZip(vv, vector)) / (norm * vvnorm),
                    0.0
                ) AS similarity
            FROM ml_w2v
            PREWHERE total > 0
                AND (empty(entities) OR has(entities, category))
                AND word NOT IN ids
            WHERE similarity >= threshold
            ORDER BY similarity DESC, word ASC
            LIMIT ?
        ),

        -- 2. Find papers mentioning EVERY selected ID, with publication.rs date rules.
        selected_papers AS (
            SELECT pmid
            FROM literature_entity_lut
            WHERE keywordId IN ids
                AND literature_entity_lut.year BETWEEN 1 AND toYear(now())
            GROUP BY pmid
            HAVING uniqExact(keywordId) = length(ids)
                AND (any(year), any(month)) BETWEEN start_date AND end_date
        ),

        -- 3. Count each candidate's distinct papers within that intersection.
        shared_paper_counts AS (
            SELECT keywordId AS word, uniqExact(pmid) AS shared_publication_count
            FROM literature_entity_lut
            PREWHERE keywordId IN (SELECT word FROM candidates)
            WHERE pmid IN (SELECT pmid FROM selected_papers)
                AND literature_entity_lut.year BETWEEN 1 AND toYear(now())
            GROUP BY keywordId
        )

    -- 4. The inner join drops zero-paper candidates; rank survivors before paging.
    SELECT
        CAST(key_idx, 'UInt64'),
        count(),
        arraySlice(
            arraySort(
                x -> (-x.3 * log1p(x.4), -x.3, x.2),
                groupArray((category, word, similarity, shared_publication_count))
            ),
            ?, ?
        )
    FROM candidates
    INNER JOIN shared_paper_counts USING (word)
";

/// The key for filtering similar entities.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct SimilarEntityKey {
    id: String,
    ids: Vec<String>,
    categories: Vec<String>,
    threshold: u64,
    dates: PublicationDateRange,
    page: Page,
}

/// Bind each request's selection, filters, page, and fixed candidate limit.
fn bind_queries(query: Query, keys: &[SimilarEntityKey]) -> Query {
    keys.iter().enumerate().fold(query, |q, (i, key)| {
        let mut all_ids = key.ids.clone();
        all_ids.push(key.id.clone());
        q.bind(all_ids)
            .bind(&key.id)
            .bind(&key.categories)
            .bind(f64::from_bits(key.threshold))
            .bind(i as u64)
            .bind(key.dates.start.0)
            .bind(key.dates.start.1)
            .bind(key.dates.end.0)
            .bind(key.dates.end.1)
            .bind(CANDIDATE_LIMIT)
            .bind(u64::from(key.page.index) * u64::from(key.page.size) + 1)
            .bind(key.page.size)
    })
}

impl Loader<SimilarEntityKey> for SimilarEntityLoader {
    type Value = SimilarEntityRow;
    type Error = async_graphql::Error;

    async fn load(
        &self,
        keys: &[SimilarEntityKey],
    ) -> Result<HashMap<SimilarEntityKey, Self::Value>, Self::Error> {
        let sql = vec![QUERY; keys.len()].join(" UNION ALL ");
        let query = bind_queries(self.ch.query(&sql), keys);

        let rows = query.fetch_all::<SimilarEntityRow>().await?;

        rows.into_iter()
            .map(|row| {
                #[allow(clippy::cast_possible_truncation)]
                let key = keys
                    .get(row.id_idx as usize)
                    .ok_or_else(|| async_graphql::Error::new("bad id_idx"))?;
                Ok((key.clone(), row))
            })
            .collect()
    }
}

#[derive(From)]
pub struct SimilarEntityLoader {
    ch: ClickHouse,
}

// ---- resolvers ----

pub struct SimilarEntityArguments {
    pub id: String,
    pub ids: Vec<String>,
    pub categories: Vec<String>,
    pub threshold: f64,
    pub start_year: Option<u32>,
    pub start_month: Option<u32>,
    pub end_year: Option<u32>,
    pub end_month: Option<u32>,
    pub page: Page,
}

/// Load the similar entities for a set of ids.
///
/// # Errors
/// Returns an [`async_graphql::Error`] if the database query fails.
pub async fn load_similar_entities(
    ctx: &Context<'_>,
    args: SimilarEntityArguments,
) -> async_graphql::Result<Paged<Similarity>> {
    let key = SimilarEntityKey {
        id: args.id.clone(),
        ids: args.ids.clone(),
        categories: args.categories.clone(),
        threshold: args.threshold.to_bits(),
        dates: PublicationDateRange::new(
            args.start_year,
            args.start_month,
            args.end_year,
            args.end_month,
        ),
        page: args.page,
    };
    let test = ctx
        .data_unchecked::<DataLoader<SimilarEntityLoader>>()
        .load_one(key)
        .await?
        .map(|r| Paged {
            count: r.total,
            rows: r.similarities,
        })
        .unwrap_or_default();
    Ok(test)
}

#[ComplexObject]
impl Similarity {
    /// Resolved Platform entity corresponding to this similar label.
    async fn object(
        &self,
        ctx: &Context<'_>,
    ) -> async_graphql::Result<Option<SimilarityUnion>, async_graphql::Error> {
        let id = self.word.clone();
        Ok(match self.category {
            Category::Target => load_target(ctx, id).await?.map(Into::into),
            Category::Disease => load_disease(ctx, id).await?.map(Into::into),
            Category::Drug => load_drug(ctx, id).await?.map(Into::into),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use async_graphql::{EmptyMutation, EmptySubscription, Schema, value};
    use clickhouse::Client;

    use super::*;
    use crate::product::{ApiSchema, CurrentProduct, Product};

    #[tokio::test]
    async fn graphql_accepts_dated_and_legacy_suggestions_for_all_entity_types() {
        let schema = ApiSchema::build(
            <CurrentProduct as Product>::Query::default(),
            EmptyMutation,
            EmptySubscription,
        )
        .finish();

        for (entity, id_argument) in [
            ("target", "ensemblId"),
            ("disease", "efoId"),
            ("drug", "chemblId"),
        ] {
            for (dates, shared_count) in [
                ("", ""),
                (
                    ", startYear: $startYear, startMonth: $startMonth, endYear: $endYear, endMonth: $endMonth",
                    "sharedPublicationCount",
                ),
            ] {
                let variables = if dates.is_empty() {
                    ""
                } else {
                    "($startYear: Int, $startMonth: Int, $endYear: Int, $endMonth: Int)"
                };
                // Skipping the root avoids database access; GraphQL still validates the query.
                let response = schema
                    .execute(format!(
                        "query Suggestions{variables} {{
                            {entity}({id_argument}: \"page\") @skip(if: true) {{
                                similarEntities(additionalIds: [\"selected\"], entityNames: [\"target\"],
                                    threshold: 0.3, page: {{index: 1, size: 15}}{dates}) {{
                                    count rows {{ id category score {shared_count} }}
                                }}
                            }}
                        }}"
                    ))
                    .await;
                assert!(
                    response.errors.is_empty(),
                    "{entity}: {:?}",
                    response.errors
                );
            }
        }
    }

    #[tokio::test]
    async fn graphql_returns_shared_counts_and_preserves_cosine_scores() {
        #[derive(SimpleObject)]
        struct Query {
            suggestions: Paged<Similarity>,
        }

        let schema = Schema::build(
            Query {
                suggestions: Paged {
                    count: 3,
                    rows: vec![Similarity {
                        category: Category::Target,
                        word: "candidate".to_string(),
                        similarity: 0.5,
                        shared_publication_count: 42,
                    }],
                },
            },
            EmptyMutation,
            EmptySubscription,
        )
        .finish();
        let response = schema
            .execute("{ suggestions { count rows { id category score sharedPublicationCount } } }")
            .await;
        assert!(response.errors.is_empty(), "{:?}", response.errors);
        assert_eq!(
            response.data,
            value!({"suggestions": {"count": 3, "rows": [{
                "id": "candidate", "category": "TARGET", "score": 0.5,
                "sharedPublicationCount": 42
            }]}})
        );
    }

    fn key(
        id: &str,
        ids: &[&str],
        categories: &[&str],
        threshold: f64,
        page: Page,
    ) -> SimilarEntityKey {
        SimilarEntityKey {
            id: id.to_string(),
            ids: ids.iter().map(|id| (*id).to_string()).collect(),
            categories: categories
                .iter()
                .map(|category| (*category).to_string())
                .collect(),
            threshold: threshold.to_bits(),
            dates: PublicationDateRange::new(None, None, None, None),
            page,
        }
    }

    /// Execute the bound production query against an isolated standalone fixture.
    fn candidates(
        fixture: &str,
        publications: &str,
        keys: &[SimilarEntityKey],
    ) -> Vec<SimilarEntityRow> {
        let sql = vec![QUERY; keys.len()].join(" UNION ALL ");
        let query = bind_queries(Client::default().query(&sql), keys);
        let output = Command::new("clickhouse-local")
            .args([
                "--multiquery",
                "--output_format_json_quote_64bit_integers=0",
                "--query",
                &format!(
                    "CREATE TABLE ml_w2v (category String, word String, vector Array(Float64), norm Float64) \
                     ENGINE = MergeTree ORDER BY word; \
                     CREATE TABLE literature_entity_lut (keywordId String, pmid String, year UInt16, month UInt8) \
                     ENGINE = MergeTree ORDER BY (keywordId, pmid); \
                     {fixture}; {publications}; {} FORMAT JSONCompactEachRow;",
                    query.sql_display()
                ),
            ])
            .output()
            .expect("clickhouse-local must be installed to run SQL integration tests");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut rows: Vec<SimilarEntityRow> = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        rows.sort_by_key(|row| row.id_idx);
        rows
    }

    fn words(row: &SimilarEntityRow) -> Vec<&str> {
        row.similarities
            .iter()
            .map(|similarity| similarity.word.as_str())
            .collect()
    }

    const COMMON_PAPER: &str = "INSERT INTO literature_entity_lut
        SELECT word, 'shared', 2020, 1 FROM ml_w2v";

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_ranks_by_logarithmic_paper_weight_and_returns_partial_pages() {
        let fixture = "INSERT INTO ml_w2v VALUES
            ('target', 'page', [1, 0], 1),
            ('target', 'two-papers', [0.9, sqrt(0.19)], 1),
            ('target', 'five-papers', [0.5, sqrt(0.75)], 1),
            ('target', 'one-paper', [0.6, 0.8], 1)";
        let publications = "
            INSERT INTO literature_entity_lut
                SELECT 'page', toString(number), 2020, 1 FROM numbers(5);
            INSERT INTO literature_entity_lut
                SELECT 'two-papers', toString(number), 2020, 1 FROM numbers(2);
            INSERT INTO literature_entity_lut
                SELECT 'five-papers', toString(number), 2020, 1 FROM numbers(5);
            INSERT INTO literature_entity_lut VALUES ('one-paper', '0', 2020, 1)";
        let keys: Vec<_> = (0..3)
            .map(|index| key("page", &[], &[], 0.3, Page { index, size: 2 }))
            .collect();
        let rows = candidates(fixture, publications, &keys);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| row.total == 3));
        // Raw paper weighting puts five-papers first; cosine alone puts one-paper second.
        assert_eq!(words(&rows[0]), ["two-papers", "five-papers"]);
        assert_eq!(words(&rows[1]), ["one-paper"]);
        assert!(rows[2].similarities.is_empty());
        assert_eq!(rows[0].similarities[0].shared_publication_count, 2);
        assert_eq!(rows[0].similarities[1].shared_publication_count, 5);
        assert_eq!(rows[1].similarities[0].shared_publication_count, 1);
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_requires_every_chip_as_the_selection_grows() {
        let fixture = "INSERT INTO ml_w2v VALUES
            ('target', 'page', [1, 0], 1),
            ('disease', 'selected-a', [1, 0], 1),
            ('drug', 'selected-b', [1, 0], 1),
            ('target', 'steady', [0.6, 0.8], 1),
            ('target', 'fading', [0.9, sqrt(0.19)], 1),
            ('target', 'partial-only', [0.95, sqrt(1 - 0.95 * 0.95)], 1)";
        let publications = "INSERT INTO literature_entity_lut VALUES
            ('page', 'full-1', 2020, 1), ('selected-a', 'full-1', 2020, 1),
            ('selected-a', 'full-1', 2020, 1), ('selected-b', 'full-1', 2020, 1),
            ('steady', 'full-1', 2020, 1),
            ('page', 'full-2', 2020, 1), ('selected-a', 'full-2', 2020, 1),
            ('selected-b', 'full-2', 2020, 1), ('steady', 'full-2', 2020, 1),
            ('fading', 'full-2', 2020, 1),
            ('page', 'a-only', 2020, 1), ('page', 'a-only', 2020, 1),
            ('selected-a', 'a-only', 2020, 1), ('fading', 'a-only', 2020, 1),
            ('partial-only', 'a-only', 2020, 1),
            ('page', 'b-only', 2020, 1), ('selected-b', 'b-only', 2020, 1),
            ('fading', 'b-only', 2020, 1), ('partial-only', 'b-only', 2020, 1)";
        let keys = [
            key("page", &["selected-a"], &["target"], 0.3, Page::default()),
            key(
                "page",
                &["selected-a", "selected-b"],
                &["target"],
                0.3,
                Page::default(),
            ),
            key(
                "page",
                &["selected-a", "unknown"],
                &["target"],
                0.3,
                Page::default(),
            ),
        ];
        let rows = candidates(fixture, publications, &keys);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].total, 3);
        assert_eq!(words(&rows[0]), ["fading", "steady", "partial-only"]);
        assert_eq!(rows[1].total, 2);
        assert_eq!(words(&rows[1]), ["steady", "fading"]);
        assert_eq!(rows[1].similarities[0].shared_publication_count, 2);
        assert_eq!(rows[1].similarities[1].shared_publication_count, 1);
        assert!(rows[2].similarities.is_empty());
        assert_eq!(rows[2].total, 0);
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_counts_distinct_full_intersections_and_ranks_before_pagination() {
        let fixture = "
            INSERT INTO ml_w2v VALUES
                ('target', 'page', [1, 0], 1),
                ('disease', 'selected', [1, 0], 1),
                ('target', 'abundant-a', [0.5, sqrt(0.75)], 1),
                ('target', 'abundant-b', [0.5, sqrt(0.75)], 1),
                ('target', 'strong', [0.6, 0.8], 1),
                ('target', 'pairwise-only', [0.95, sqrt(1 - 0.95 * 0.95)], 1),
                ('target', 'no-papers', [1, 0], 1)";
        let publications = "
            INSERT INTO literature_entity_lut VALUES
                ('page', 'p1', 2020, 1), ('selected', 'p1', 2020, 1),
                ('abundant-a', 'p1', 2020, 1), ('abundant-a', 'p1', 2020, 1),
                ('abundant-b', 'p1', 2020, 1), ('strong', 'p1', 2020, 1),
                ('page', 'p2', 2020, 2), ('selected', 'p2', 2020, 2),
                ('abundant-a', 'p2', 2020, 2), ('abundant-b', 'p2', 2020, 2),
                ('page', 'p3', 2020, 1), ('pairwise-only', 'p3', 2020, 1),
                ('selected', 'p4', 2020, 1), ('pairwise-only', 'p4', 2020, 1)";
        let mut keys = vec![key(
            "page",
            &["selected", "selected", "page"],
            &["target"],
            0.1,
            Page::default(),
        )];
        for index in 0..4 {
            keys.push(SimilarEntityKey {
                page: Page { index, size: 1 },
                ..keys[0].clone()
            });
        }
        for month in [1, 2] {
            keys.push(SimilarEntityKey {
                dates: PublicationDateRange::new(Some(2020), Some(month), Some(2020), Some(month)),
                ..keys[0].clone()
            });
        }
        let rows = candidates(fixture, publications, &keys);
        assert_eq!(rows.len(), 7);
        assert!(rows[..6].iter().all(|row| row.total == 3));
        assert_eq!(words(&rows[0]), ["abundant-a", "abundant-b", "strong"]);
        assert_eq!(
            rows[0]
                .similarities
                .iter()
                .map(|row| row.shared_publication_count)
                .collect::<Vec<_>>(),
            [2, 2, 1]
        );
        assert!((rows[0].similarities[0].similarity - 0.5).abs() < 1e-12);
        assert!((rows[0].similarities[2].similarity - 0.6).abs() < 1e-12);
        for (row, expected) in rows[1..4]
            .iter()
            .zip(["abundant-a", "abundant-b", "strong"])
        {
            assert_eq!(words(row), [expected]);
        }
        assert!(rows[4].similarities.is_empty());
        assert_eq!(words(&rows[5]), ["strong", "abundant-a", "abundant-b"]);
        assert_eq!(words(&rows[6]), ["abundant-a", "abundant-b"]);
        assert_eq!(rows[6].total, 2);
        assert!(rows[5..].iter().all(|row| {
            row.similarities
                .iter()
                .all(|similarity| similarity.shared_publication_count == 1)
        }));
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_applies_inclusive_publication_dates_and_keeps_batched_ranges_separate() {
        let fixture = "INSERT INTO ml_w2v VALUES
            ('target', 'page', [1, 0], 1), ('target', 'candidate', [1, 0], 1)";
        let publications = "
            INSERT INTO literature_entity_lut
            SELECT keyword, pmid, year, month FROM values(
                'pmid String, year UInt16, month UInt8',
                ('before', 2019, 12), ('start', 2020, 1), ('end', 2020, 2),
                ('after', 2020, 3), ('next-year', 2021, 1), ('undated', 0, 1)
            ) ARRAY JOIN ['page', 'candidate'] AS keyword;
            INSERT INTO literature_entity_lut VALUES
                ('page', 'future', toYear(now()) + 1, 1),
                ('candidate', 'future', toYear(now()) + 1, 1)";
        let cases = [
            ((None, None, None, None), 5),
            ((Some(2020), Some(1), Some(2020), Some(2)), 2),
            ((Some(2020), Some(2), Some(2020), Some(2)), 1),
            ((Some(2020), Some(2), None, None), 3),
            ((None, None, Some(2020), Some(2)), 3),
            ((Some(2020), None, Some(2020), None), 3),
            ((None, Some(2), None, Some(2)), 5),
            ((Some(2020), Some(3), Some(2020), Some(1)), 0),
            ((Some(2018), None, Some(2018), None), 0),
        ];
        let keys: Vec<_> = cases
            .iter()
            .map(|(dates, _)| SimilarEntityKey {
                dates: PublicationDateRange::new(dates.0, dates.1, dates.2, dates.3),
                ..key("page", &[], &[], 0.5, Page::default())
            })
            .collect();
        let rows = candidates(fixture, publications, &keys);
        assert_eq!(rows.len(), cases.len());
        for (row, (dates, expected)) in rows.iter().zip(cases) {
            if expected == 0 {
                assert_eq!(row.total, 0, "{dates:?}");
                assert!(row.similarities.is_empty());
            } else {
                assert_eq!(row.total, 1, "{dates:?}");
                assert_eq!(words(row), ["candidate"]);
                assert_eq!(
                    row.similarities[0].shared_publication_count, expected,
                    "{dates:?}"
                );
            }
        }
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_does_not_refill_the_candidate_pool_after_dropping_zero_counts() {
        let fixture = "
            INSERT INTO ml_w2v VALUES
                ('target', 'page', [1, 0], 1), ('drug', 'z-high-similarity', [1, 0], 1);
            INSERT INTO ml_w2v
                SELECT 'target', concat('target', leftPad(toString(number), 3, '0')),
                    [0.5, sqrt(0.75)], 1
                FROM numbers(305)";
        let publications = "INSERT INTO literature_entity_lut VALUES
            ('page', 'shared', 2020, 1), ('target300', 'shared', 2020, 1),
            ('z-high-similarity', 'shared', 2020, 1)";
        let rows = candidates(
            fixture,
            publications,
            &[
                key("page", &[], &["target"], 0.5, Page::default()),
                key("page", &[], &[], 0.5, Page::default()),
            ],
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].total, 0);
        assert!(rows[0].similarities.is_empty());
        assert_eq!(rows[1].total, 1);
        assert_eq!(words(&rows[1]), ["z-high-similarity"]);
    }

    #[test]
    fn binds_each_selection_and_widens_page_offsets() {
        let keys = [
            key(
                "page",
                &["selected"],
                &["target"],
                0.5,
                Page { index: 1, size: 15 },
            ),
            key(
                "other",
                &[],
                &[],
                0.3,
                Page {
                    index: 65_536,
                    size: 65_536,
                },
            ),
        ];
        let query = Client::default().query(
            "SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ? \
             UNION ALL SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?",
        );
        assert_eq!(
            bind_queries(query, &keys).sql_display().to_string(),
            "SELECT ['selected','page'], 'page', ['target'], 0.5, 0, 0, 1, 9999, 12, 300, 16, 15 \
             UNION ALL SELECT ['other'], 'other', [], 0.3, 1, 0, 1, 9999, 12, 300, 4294967297, 65536"
        );
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_filters_and_excludes_selected_entities_before_limiting() {
        let fixture = "
            INSERT INTO ml_w2v VALUES
                ('target', '000-page', [1, 0], 1),
                ('target', '001-selected', [1, 0], 1);
            INSERT INTO ml_w2v
                SELECT 'drug', concat('drug', leftPad(toString(number), 3, '0')), [1, 0], 1
                FROM numbers(310);
            INSERT INTO ml_w2v
                SELECT 'target', concat('target', leftPad(toString(number), 3, '0')), [1, 0], 1
                FROM numbers(305)";
        let keys: Vec<_> = [
            Page { index: 0, size: 15 },
            Page { index: 1, size: 15 },
            Page {
                index: 19,
                size: 15,
            },
            Page {
                index: 20,
                size: 15,
            },
            Page {
                index: 0,
                size: 500,
            },
            Page {
                index: 65_536,
                size: 65_536,
            },
        ]
        .into_iter()
        .map(|page| key("000-page", &["001-selected"], &["target"], 0.5, page))
        .collect();
        let rows = candidates(fixture, COMMON_PAPER, &keys);
        assert_eq!(rows.len(), 6);
        assert!(rows.iter().all(|row| row.total == 300));
        for (row, start) in [(&rows[0], 0), (&rows[1], 15), (&rows[2], 285)] {
            let expected: Vec<_> = (start..start + 15)
                .map(|i| format!("target{i:03}"))
                .collect();
            assert_eq!(words(row), expected);
        }
        assert!(rows[3].similarities.is_empty());
        assert_eq!(rows[4].similarities.len(), 300);
        assert_eq!(rows[4].similarities.last().unwrap().word, "target299");
        assert!(rows[5].similarities.is_empty());
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_uses_all_selected_vectors_and_keeps_batched_filters_separate() {
        let fixture = "
            INSERT INTO ml_w2v VALUES
                ('target', 'page', [1, 0], 1),
                ('disease', 'selected', [0, 1], 1),
                ('target', 'diagonal', [1, 1], sqrt(2)),
                ('target', 'horizontal', [1, 0], 1),
                ('target', 'vertical', [0, 1], 1),
                ('target', 'negative', [-1, 0], 1),
                ('drug', 'drug', [1, 1], sqrt(2))";
        let keys = [
            key(
                "page",
                &["selected", "selected", "page"],
                &["target"],
                0.7,
                Page::default(),
            ),
            key("page", &["selected"], &[], 0.7, Page::default()),
            key("page", &["selected"], &["disease"], 0.7, Page::default()),
            key("missing", &["selected"], &[], 0.7, Page::default()),
            key("page", &[], &["target"], 0.7, Page::default()),
        ];
        let rows = candidates(fixture, COMMON_PAPER, &keys);
        assert_eq!(rows.len(), 5);
        assert_eq!(words(&rows[0]), ["diagonal", "horizontal", "vertical"]);
        assert_eq!(rows[0].total, 3);
        assert!(rows[0].similarities[0].similarity > rows[0].similarities[1].similarity);
        assert_eq!(
            words(&rows[1]),
            ["diagonal", "drug", "horizontal", "vertical"]
        );
        assert_eq!(rows[1].total, 4);
        for row in &rows[2..4] {
            assert_eq!(row.total, 0);
            assert!(row.similarities.is_empty());
        }
        assert_eq!(words(&rows[4]), ["horizontal", "diagonal"]);
        assert_eq!(rows[4].total, 2);
    }

    #[test]
    #[ignore = "requires clickhouse-local; run with --include-ignored"]
    fn sql_includes_the_threshold_boundary_and_handles_zero_vectors() {
        let fixture = "
            INSERT INTO ml_w2v VALUES
                ('target', 'page', [1, 0], 1),
                ('drug', 'at-threshold', [0.5, sqrt(0.75)], 1),
                ('drug', 'below-threshold', [0.49, sqrt(1 - 0.49 * 0.49)], 1),
                ('drug', 'above-threshold', [1, 0], 1),
                ('drug', 'zero', [0, 0], 0)";
        let keys = [
            key("page", &[], &["drug"], 0.5, Page::default()),
            key("page", &[], &["drug"], 1.0, Page::default()),
            key("zero", &[], &["drug"], 0.5, Page::default()),
            key("page", &[], &["drug"], 0.0, Page::default()),
        ];
        let rows = candidates(fixture, COMMON_PAPER, &keys);
        assert_eq!(rows.len(), 4);
        assert_eq!(words(&rows[0]), ["above-threshold", "at-threshold"]);
        assert_eq!(rows[0].total, 2);
        assert_eq!(words(&rows[1]), ["above-threshold"]);
        assert_eq!(rows[1].total, 1);
        assert!(rows[2].similarities.is_empty());
        assert_eq!(rows[2].total, 0);
        assert_eq!(
            words(&rows[3]),
            ["above-threshold", "at-threshold", "below-threshold", "zero"]
        );
        assert!(
            rows[3]
                .similarities
                .iter()
                .all(|similarity| similarity.similarity.is_finite())
        );
    }
}
