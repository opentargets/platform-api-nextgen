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
        ? AS ids,
        ? AS id,
        CAST(?, 'Array(String)') AS entities,
        ? AS threshold,
        ? AS key_idx,
        (SELECT sumForEach(vector) FROM ml_w2v PREWHERE word IN ids) AS vv,
        (SELECT count() FROM ml_w2v PREWHERE word = id) AS total,
        sqrt(arraySum(x -> x * x, vv)) AS vvnorm
    SELECT
        CAST(key_idx, 'UInt64'),
        count(),
        arraySlice(arraySort(x -> (-x.3, x.2), groupArray((category, word, similarity))), ?, ?)
    FROM (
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
    )
";

/// The key for filtering similar entities.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct SimilarEntityKey {
    id: String,
    ids: Vec<String>,
    categories: Vec<String>,
    threshold: u64,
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
            .bind(u64::from(key.page.index) * u64::from(key.page.size) + 1)
            .bind(key.page.size)
            .bind(CANDIDATE_LIMIT)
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

    use clickhouse::Client;

    use super::*;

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
            page,
        }
    }

    /// Execute the bound production query against an isolated standalone fixture.
    fn candidates(fixture: &str, keys: &[SimilarEntityKey]) -> Vec<SimilarEntityRow> {
        let sql = vec![QUERY; keys.len()].join(" UNION ALL ");
        let query = bind_queries(Client::default().query(&sql), keys);
        let output = Command::new("clickhouse-local")
            .args([
                "--multiquery",
                "--output_format_json_quote_64bit_integers=0",
                "--query",
                &format!(
                    "CREATE TABLE ml_w2v (category String, word String, vector Array(Float64), norm Float64) \
                     ENGINE = MergeTree ORDER BY word; {fixture}; {} FORMAT JSONCompactEachRow;",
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
        let query = Client::default()
            .query("SELECT ?, ?, ?, ?, ?, ?, ?, ? UNION ALL SELECT ?, ?, ?, ?, ?, ?, ?, ?");
        assert_eq!(
            bind_queries(query, &keys).sql_display().to_string(),
            "SELECT ['selected','page'], 'page', ['target'], 0.5, 0, 16, 15, 300 \
             UNION ALL SELECT ['other'], 'other', [], 0.3, 1, 4294967297, 65536, 300"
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
        let rows = candidates(fixture, &keys);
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
        let rows = candidates(fixture, &keys);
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
        let rows = candidates(fixture, &keys);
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
