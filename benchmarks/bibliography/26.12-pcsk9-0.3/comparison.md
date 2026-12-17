# PCSK9 after five new selections

**315 papers remained after five selections** on the local 26.12.1-dev build at threshold 0.3. The historical path on API 26.12.0 at 0.5 ended with 87. Both began with the same 17,544 PCSK9 papers on dataset 26.12.

Each run added the first selectable suggestion while keeping all earlier choices. The two paths first diverge at step 2, reach the same set at step 3 and diverge again at step 4. The difference at step 5 reflects different selections. The [fixed replay at 0.5](../26.12-after/comparison.md) holds the inputs constant.

| Step | Added at 0.5 | Papers before | Added at 0.3 | Papers after | Zero before | Zero after |
| ---: | --- | ---: | --- | ---: | ---: | ---: |
| 0 | PCSK9 only | 17,544 | PCSK9 only | 17,544 | 0 | 0 |
| 1 | EVOLOCUMAB | 2,894 | EVOLOCUMAB | 2,894 | 0 | 0 |
| 2 | INCLISIRAN | 817 | ALIROCUMAB | 2,039 | 0 | 0 |
| 3 | ALIROCUMAB | 742 | INCLISIRAN | 742 | 0 | 0 |
| 4 | LOMITAPIDE | 120 | EZETIMIBE | 548 | 4 | 0 |
| 5 | EVINACUMAB | 87 | BEMPEDOIC ACID | 315 | 4 | 0 |

Papers are the remaining publications after the choice in that row. The last two columns count zero-paper suggestions offered for the next selection.

## What changed at the lower cutoff

On the new build, lowering the cutoff from 0.5 to 0.3 increased the initial eligible PCSK9 suggestions from 222 to 265. At steps 0, 1 and 3, both runs on the new build had the same selected entities. Their first 15 suggestions were identical and in the same order at both thresholds. The lowest similarity across all 90 rows at 0.3 was 0.594. This run alone does not establish a benefit from lowering the cutoff for the first page.

## Verification

All 87 requests succeeded. The starting page and five subsequent pages each returned 15 selectable suggestions. All 90 `sharedPublicationCount` values were positive and matched independent `literatureOcurrences` queries. Each choice left exactly the number of papers predicted on the preceding page. No selected entity reappeared. The final page ranked familial hypercholesterolemia first with 249 shared papers. It was not selected.

The ranked tables compare the two paths at the same step number. At steps 2, 4 and 5, the underlying selections differ.

## Request times

Each entry is the median of five sequential suggestion requests in milliseconds. A fresh body changes the GraphQL alias. Repeating an identical body can reuse cached responses. Publication lookups were timed separately and are excluded.

The baseline used the public HTTPS API. The new build ran locally with ClickHouse reached through a port forward. Network paths, caching and deployment conditions differ, so these observations cannot isolate the cost of the ranking change.

| Case | Fresh before | Fresh after | Repeat before | Repeat after |
| --- | ---: | ---: | ---: | ---: |
| `pcsk9_all` | 106.165 | 155.710 | 55.521 | 2.682 |
| `pcsk9_chain_1` | 99.605 | 152.074 | 48.728 | 3.097 |
| `pcsk9_chain_2` | 102.897 | 160.141 | 51.070 | 2.641 |
| `pcsk9_chain_3` | 101.463 | 151.076 | 50.290 | 3.058 |
| `pcsk9_chain_4` | 103.640 | 161.439 | 52.200 | 2.779 |
| `pcsk9_chain_5` | 102.172 | 256.843 | 51.823 | 2.934 |

## Ranked results

Each row compares **API rank**. The label *(selected)* marks the page entity or an earlier choice hidden by the widget. A dash means the API returned no row at that rank. Papers count publications containing the page entity, every selection and the suggestion, within the requested dates. **0** means selecting that suggestion would leave no papers.

The new API orders candidates by cosine similarity × ln(1 + shared papers), using unrounded values. Cosines below are rounded to three decimals. The old API ranked by similarity alone.

### Step 0

**Before at 0.5** · PCSK9 · 17,544 papers

**After at 0.3** · PCSK9 · 17,544 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | PCSK9 *(selected)* | 1.000 | 17,544 | EVOLOCUMAB | 0.868 | 2,894 |
| 2 | EVOLOCUMAB | 0.868 | 2,894 | familial hypercholesterolemia | 0.774 | 6,852 |
| 3 | NPC1L1 | 0.863 | 822 | ALIROCUMAB | 0.861 | 2,605 |
| 4 | ALIROCUMAB | 0.861 | 2,605 | EZETIMIBE | 0.785 | 4,662 |
| 5 | INCLISIRAN | 0.861 | 1,454 | APOB | 0.750 | 5,161 |
| 6 | LOMITAPIDE | 0.840 | 483 | INCLISIRAN | 0.861 | 1,454 |
| 7 | BEMPEDOIC ACID | 0.834 | 1,018 | LDLR | 0.689 | 7,535 |
| 8 | homozygous familial hypercholesterolemia | 0.816 | 477 | Hypercholesterolemia | 0.708 | 5,368 |
| 9 | EVINACUMAB | 0.815 | 379 | NPC1L1 | 0.863 | 822 |
| 10 | LERODALCIBEP | 0.800 | 50 | BEMPEDOIC ACID | 0.834 | 1,018 |
| 11 | COG2 | 0.796 | 525 | CHOLESTEROL | 0.602 | 13,624 |
| 12 | INCLISIRAN SODIUM | 0.792 | 42 | LPA | 0.771 | 1,164 |
| 13 | PLTP | 0.789 | 157 | CETP | 0.754 | 1,278 |
| 14 | RECATICIMAB | 0.787 | 20 | atherosclerosis | 0.594 | 8,127 |
| 15 | EZETIMIBE | 0.785 | 4,662 | ATORVASTATIN | 0.672 | 2,466 |

### Step 1

**Before at 0.5** · PCSK9 + evolocumab · 2,894 papers

**After at 0.3** · PCSK9 + evolocumab · 2,894 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | EVOLOCUMAB *(selected)* | 0.970 | 2,894 | ALIROCUMAB | 0.940 | 2,039 |
| 2 | PCSK9 *(selected)* | 0.963 | 2,894 | EZETIMIBE | 0.864 | 1,625 |
| 3 | INCLISIRAN | 0.951 | 817 | INCLISIRAN | 0.951 | 817 |
| 4 | ALIROCUMAB | 0.940 | 2,039 | familial hypercholesterolemia | 0.801 | 1,707 |
| 5 | LOMITAPIDE | 0.915 | 237 | BEMPEDOIC ACID | 0.899 | 470 |
| 6 | BEMPEDOIC ACID | 0.899 | 470 | APOB | 0.778 | 1,156 |
| 7 | EVINACUMAB | 0.894 | 202 | LDLR | 0.717 | 1,494 |
| 8 | homozygous familial hypercholesterolemia | 0.888 | 208 | ATORVASTATIN | 0.750 | 1,002 |
| 9 | LERODALCIBEP | 0.876 | 41 | Hypercholesterolemia | 0.710 | 1,360 |
| 10 | INCLISIRAN SODIUM | 0.875 | 26 | CHOLESTEROL | 0.637 | 2,658 |
| 11 | EZETIMIBE | 0.864 | 1,625 | LOMITAPIDE | 0.915 | 237 |
| 12 | RECATICIMAB | 0.863 | 9 | EVINACUMAB | 0.894 | 202 |
| 13 | ONGERICIMAB | 0.855 | 9 | homozygous familial hypercholesterolemia | 0.888 | 208 |
| 14 | NPC1L1 | 0.855 | 230 | ROSUVASTATIN | 0.701 | 831 |
| 15 | FROVOCIMAB | 0.853 | 22 | LPA | 0.791 | 377 |

### Step 2

**Before at 0.5** · PCSK9 + evolocumab + inclisiran · 817 papers

**After at 0.3** · PCSK9 + evolocumab + alirocumab · 2,039 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | EVOLOCUMAB *(selected)* | 0.981 | 817 | INCLISIRAN | 0.971 | 742 |
| 2 | INCLISIRAN *(selected)* | 0.976 | 817 | EZETIMIBE | 0.881 | 1,281 |
| 3 | ALIROCUMAB | 0.959 | 742 | familial hypercholesterolemia | 0.801 | 1,356 |
| 4 | PCSK9 *(selected)* | 0.942 | 817 | BEMPEDOIC ACID | 0.913 | 415 |
| 5 | LOMITAPIDE | 0.936 | 126 | APOB | 0.785 | 933 |
| 6 | EVINACUMAB | 0.917 | 155 | ATORVASTATIN | 0.765 | 792 |
| 7 | BEMPEDOIC ACID | 0.912 | 341 | LDLR | 0.720 | 1,196 |
| 8 | homozygous familial hypercholesterolemia | 0.906 | 107 | Hypercholesterolemia | 0.708 | 1,100 |
| 9 | LERODALCIBEP | 0.897 | 36 | LOMITAPIDE | 0.930 | 196 |
| 10 | INCLISIRAN SODIUM | 0.891 | 26 | CHOLESTEROL | 0.642 | 1,917 |
| 11 | RECATICIMAB | 0.880 | 7 | EVINACUMAB | 0.912 | 174 |
| 12 | EZETIMIBE | 0.879 | 592 | ROSUVASTATIN | 0.719 | 651 |
| 13 | BMS-962476 | 0.878 | 9 | homozygous familial hypercholesterolemia | 0.904 | 164 |
| 14 | FROVOCIMAB | 0.876 | 10 | PRAVASTATIN | 0.789 | 331 |
| 15 | ONGERICIMAB | 0.874 | 5 | LPA | 0.793 | 312 |

### Step 3

**Before at 0.5** · PCSK9 + evolocumab + inclisiran + alirocumab · 742 papers

**After at 0.3** · PCSK9 + evolocumab + alirocumab + inclisiran · 742 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | INCLISIRAN *(selected)* | 0.983 | 742 | EZETIMIBE | 0.886 | 548 |
| 2 | EVOLOCUMAB *(selected)* | 0.981 | 742 | BEMPEDOIC ACID | 0.917 | 323 |
| 3 | ALIROCUMAB *(selected)* | 0.978 | 742 | familial hypercholesterolemia | 0.798 | 580 |
| 4 | LOMITAPIDE | 0.939 | 120 | APOB | 0.784 | 444 |
| 5 | PCSK9 *(selected)* | 0.927 | 742 | EVINACUMAB | 0.923 | 145 |
| 6 | EVINACUMAB | 0.923 | 145 | LDLR | 0.725 | 522 |
| 7 | BEMPEDOIC ACID | 0.917 | 323 | LOMITAPIDE | 0.939 | 120 |
| 8 | homozygous familial hypercholesterolemia | 0.912 | 101 | ATORVASTATIN | 0.757 | 312 |
| 9 | LERODALCIBEP | 0.900 | 36 | Hypercholesterolemia | 0.702 | 483 |
| 10 | INCLISIRAN SODIUM | 0.896 | 23 | CHOLESTEROL | 0.648 | 722 |
| 11 | EZETIMIBE | 0.886 | 548 | homozygous familial hypercholesterolemia | 0.912 | 101 |
| 12 | BMS-962476 | 0.884 | 9 | LPA | 0.791 | 166 |
| 13 | FROVOCIMAB | 0.883 | 10 | NPC1L1 | 0.841 | 122 |
| 14 | RECATICIMAB | 0.883 | 7 | ANGPTL3 | 0.776 | 178 |
| 15 | ONGERICIMAB | 0.878 | 5 | COG2 | 0.844 | 116 |

### Step 4

**Before at 0.5** · PCSK9 + evolocumab + inclisiran + alirocumab + lomitapide · 120 papers

**After at 0.3** · PCSK9 + evolocumab + alirocumab + inclisiran + ezetimibe · 548 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | INCLISIRAN *(selected)* | 0.985 | 120 | BEMPEDOIC ACID | 0.927 | 315 |
| 2 | EVOLOCUMAB *(selected)* | 0.980 | 120 | familial hypercholesterolemia | 0.796 | 448 |
| 3 | ALIROCUMAB *(selected)* | 0.978 | 120 | APOB | 0.792 | 361 |
| 4 | LOMITAPIDE *(selected)* | 0.954 | 120 | LDLR | 0.769 | 393 |
| 5 | EVINACUMAB | 0.938 | 87 | EVINACUMAB | 0.934 | 134 |
| 6 | BEMPEDOIC ACID | 0.925 | 82 | LOMITAPIDE | 0.949 | 116 |
| 7 | homozygous familial hypercholesterolemia | 0.925 | 67 | ATORVASTATIN | 0.783 | 279 |
| 8 | PCSK9 *(selected)* | 0.922 | 120 | CHOLESTEROL | 0.692 | 542 |
| 9 | LERODALCIBEP | 0.911 | 12 | homozygous familial hypercholesterolemia | 0.925 | 95 |
| 10 | INCLISIRAN SODIUM | 0.907 | 5 | ROSUVASTATIN | 0.765 | 249 |
| 11 | BMS-962476 | 0.896 | 0 | Hypercholesterolemia | 0.698 | 381 |
| 12 | RECATICIMAB | 0.895 | 0 | ANGPTL3 | 0.811 | 155 |
| 13 | EZETIMIBE | 0.895 | 116 | NPC1L1 | 0.839 | 119 |
| 14 | FROVOCIMAB | 0.894 | 0 | PRAVASTATIN | 0.806 | 141 |
| 15 | ONGERICIMAB | 0.889 | 0 | COG2 | 0.851 | 95 |

### Step 5

**Before at 0.5** · PCSK9 + evolocumab + inclisiran + alirocumab + lomitapide + evinacumab · 87 papers

**After at 0.3** · PCSK9 + evolocumab + alirocumab + inclisiran + ezetimibe + bempedoic acid · 315 papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | INCLISIRAN *(selected)* | 0.986 | 87 | familial hypercholesterolemia | 0.799 | 249 |
| 2 | EVOLOCUMAB *(selected)* | 0.978 | 87 | EVINACUMAB | 0.941 | 101 |
| 3 | ALIROCUMAB *(selected)* | 0.976 | 87 | APOB | 0.800 | 206 |
| 4 | LOMITAPIDE *(selected)* | 0.964 | 87 | LOMITAPIDE | 0.955 | 81 |
| 5 | EVINACUMAB *(selected)* | 0.952 | 87 | ATORVASTATIN | 0.791 | 174 |
| 6 | homozygous familial hypercholesterolemia | 0.936 | 60 | LDLR | 0.763 | 209 |
| 7 | BEMPEDOIC ACID | 0.932 | 63 | CHOLESTEROL | 0.700 | 311 |
| 8 | LERODALCIBEP | 0.922 | 8 | ROSUVASTATIN | 0.770 | 166 |
| 9 | INCLISIRAN SODIUM | 0.917 | 5 | ANGPTL3 | 0.812 | 114 |
| 10 | PCSK9 *(selected)* | 0.915 | 87 | NPC1L1 | 0.847 | 91 |
| 11 | BMS-962476 | 0.908 | 0 | Hypercholesterolemia | 0.712 | 213 |
| 12 | RECATICIMAB | 0.906 | 0 | homozygous familial hypercholesterolemia | 0.933 | 59 |
| 13 | FROVOCIMAB | 0.906 | 0 | PRAVASTATIN | 0.811 | 103 |
| 14 | EZETIMIBE | 0.900 | 83 | HMGCR | 0.731 | 139 |
| 15 | ONGERICIMAB | 0.898 | 0 | LPA | 0.803 | 78 |

[Before results](../26.12-before/results.json) · [After results](results.json) · [Checks](validation.json) · [Comparison data](comparison.json) · [Raw GraphQL requests and responses](requests.jsonl)
