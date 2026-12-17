# Bibliography suggestions across 19 fixed selections

**Zero-paper suggestions fell from 31 of 254 selectable rows (12.2%) to 0 of 276.** All 19 selections retained the same publication totals. The new build returned 53 more suggestions backed by at least one paper.

The 9 December baseline used the public Platform API 26.12.0. The 14 December replay used the local API 26.12.1-dev. Both used dataset 26.12 (platform2612), threshold 0.5 and a first page of up to 15 suggestions. The replay kept every original selection, including all five PCSK9 steps. The [fresh PCSK9 run at 0.3](../26.12-pcsk9-0.3/comparison.md) follows the new rankings instead.

| Measure | Before | After |
| --- | --- | --- |
| Cases with a zero-paper suggestion | 6 | 0 |
| API rows returned | 285 | 276 |
| Page entity or earlier selections hidden | 31 | 0 |
| Selectable suggestions | 254 | 276 |
| With at least one paper | 223 | 276 |
| With zero papers | 31 | 0 |
| With fewer than 10 papers, including zero | 60 | 6 |
| Median papers per selectable suggestion | 109 | 608.5 |
| Fresh request, median of case medians | 103.240 ms | 148.702 ms |
| Repeated request, median of case medians | 54.453 ms | 3.199 ms |

Rows are counted once per case. A suggestion that appears in two cases counts twice. Hidden rows are excluded from all shared-paper statistics. Timing differences include network and cache effects.

## Examples to review

- **Colorectal neoplasm, targets only.** Seven of 15 suggestions led to zero papers before. All 15 now have at least 11. CEACAM5 leads with 464 papers. The previous first suggestion, RFX4-AS1, had one.
- **RFX4-AS1.** All 14 selectable suggestions previously led to zero papers. The new API returns six with one to five papers each. This is the only shorter page and accounts for every new suggestion below ten papers.
- **Date filters.** PCSK9 had 17,544 papers overall and 8,775 in 2020–2024. Its shared count with evolocumab fell from 2,894 to 1,567 in that window. For NOD2 the same window reduced the selection from 12,770 papers to 5,203. The new API used these dates for ranking as well as publication checks.
- **Five original PCSK9 selections.** Both runs retained 87 papers. The original page offered nine selectable suggestions, four with zero papers. The new page offers 15, all with at least 35 papers.

## Verification

All 267 local requests succeeded. All 276 reported `sharedPublicationCount` values matched separate `literatureOcurrences` queries. Every first page followed the expected ranking, respected the category and similarity filters and excluded the page entity and previously selected IDs. All ten samples per case agreed. These checks establish shared evidence for the returned suggestions. Reviewing biological relevance still requires domain judgment.

## First page by selection

Each pair shows before → after. The PCSK9 steps use the exact historical selections listed in the ranked tables.

| Selection | Papers | Selectable | Zero papers | Under 10 | Median shared |
| --- | ---: | ---: | ---: | ---: | ---: |
| NOD2 | 12,770 | 14 → 15 | 1 → 0 | 1 → 0 | 158 → 1616 |
| colorectal neoplasm | 7,729 | 14 → 15 | 0 → 0 | 0 → 0 | 176 → 1028 |
| PCSK9 | 17,544 | 14 → 15 | 0 → 0 | 0 → 0 | 504 → 2894 |
| TP53 | 361,916 | 14 → 15 | 0 → 0 | 1 → 0 | 423.5 → 4477 |
| ATORVASTATIN | 31,214 | 14 → 15 | 0 → 0 | 1 → 0 | 1679.5 → 3689 |
| METFORMIN | 95,787 | 14 → 15 | 0 → 0 | 1 → 0 | 1889 → 6149 |
| ADALIMUMAB | 24,021 | 14 → 15 | 0 → 0 | 0 → 0 | 2470 → 3864 |
| RFX4-AS1 | 5 | 14 → 6 | 14 → 0 | 14 → 6 | 0 → 1.5 |
| NOD2 diseases | 12,770 | 15 → 15 | 0 → 0 | 5 → 0 | 22 → 261 |
| Colorectal neoplasm targets | 7,729 | 15 → 15 | 7 → 0 | 8 → 0 | 1 → 83 |
| PCSK9 diseases | 17,544 | 15 → 15 | 0 → 0 | 1 → 0 | 171 → 566 |
| PCSK9 + COG2 | 525 | 13 → 15 | 0 → 0 | 2 → 0 | 55 → 235 |
| PCSK9, 2020–2024 | 8,775 | 14 → 15 | 0 → 0 | 1 → 0 | 298.5 → 1567 |
| NOD2 diseases, 2020–2024 | 5,203 | 15 → 15 | 1 → 0 | 6 → 0 | 11 → 134 |
| PCSK9 step 1 | 2,894 | 13 → 15 | 0 → 0 | 2 → 0 | 208 → 1002 |
| PCSK9 step 2 | 817 | 12 → 15 | 0 → 0 | 3 → 0 | 71.5 → 341 |
| PCSK9 step 3 | 742 | 11 → 15 | 0 → 0 | 3 → 0 | 36 → 312 |
| PCSK9 step 4 | 120 | 10 → 15 | 4 → 0 | 5 → 0 | 8.5 → 86 |
| PCSK9 step 5 | 87 | 9 → 15 | 4 → 0 | 6 → 0 | 5 → 63 |

## Request times

Each entry is the median of five sequential suggestion requests in milliseconds. A fresh body changes the GraphQL alias. Repeating an identical body can reuse cached responses. Publication lookups were timed separately and are excluded.

The baseline used the public HTTPS API. The new build ran locally with ClickHouse reached through a port forward. Network paths, caching and deployment conditions differ, so these observations cannot isolate the cost of the ranking change.

| Case | Fresh before | Fresh after | Repeat before | Repeat after |
| --- | ---: | ---: | ---: | ---: |
| `nod2_all` | 99.586 | 147.656 | 51.787 | 3.222 |
| `colorectal_all` | 101.071 | 143.548 | 56.318 | 2.521 |
| `pcsk9_all` | 106.165 | 158.431 | 55.521 | 3.109 |
| `tp53_all` | 109.990 | 178.774 | 138.430 | 3.276 |
| `atorvastatin_all` | 160.671 | 155.343 | 109.832 | 3.358 |
| `metformin_all` | 204.307 | 193.067 | 57.104 | 2.566 |
| `adalimumab_all` | 103.724 | 144.600 | 54.453 | 3.199 |
| `rfx4_as1_all` | 106.379 | 126.663 | 52.448 | 3.334 |
| `nod2_diseases` | 83.039 | 91.434 | 88.977 | 3.251 |
| `colorectal_targets` | 189.408 | 100.138 | 188.518 | 3.278 |
| `pcsk9_diseases` | 129.353 | 96.842 | 95.528 | 3.298 |
| `pcsk9_cog2_all` | 103.240 | 149.818 | 51.011 | 2.825 |
| `pcsk9_all_2020_2024` | 95.767 | 142.576 | 55.887 | 3.015 |
| `nod2_diseases_2020_2024` | 82.125 | 92.055 | 50.116 | 2.702 |
| `pcsk9_chain_1` | 99.605 | 148.702 | 48.728 | 3.349 |
| `pcsk9_chain_2` | 102.897 | 159.145 | 51.070 | 2.926 |
| `pcsk9_chain_3` | 101.463 | 152.641 | 50.290 | 2.942 |
| `pcsk9_chain_4` | 103.640 | 163.721 | 52.200 | 2.991 |
| `pcsk9_chain_5` | 102.172 | 164.320 | 51.823 | 3.334 |

## Ranked results

Each row compares **API rank**. The label *(selected)* marks the page entity or an earlier choice hidden by the widget. A dash means the API returned no row at that rank. Papers count publications containing the page entity, every selection and the suggestion, within the requested dates. **0** means selecting that suggestion would leave no papers.

The new API orders candidates by cosine similarity × ln(1 + shared papers), using unrounded values. Cosines below are rounded to three decimals. The old API ranked by similarity alone.

### 1. NOD2

**12,770 papers** in both runs · 14 → 15 selectable · 1 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | NOD2 *(selected)* | 1.000 | 12,770 | RIPK2 | 0.873 | 1,094 |
| 2 | RIPK2 | 0.873 | 1,094 | IL18 | 0.769 | 2,498 |
| 3 | REG3G | 0.791 | 154 | inflammatory bowel disease | 0.709 | 4,395 |
| 4 | IL23A | 0.785 | 300 | Crohn disease | 0.670 | 4,714 |
| 5 | ERITORAN | 0.785 | 18 | IL6 | 0.629 | 5,614 |
| 6 | TNFAIP3 | 0.783 | 385 | TLR3 | 0.710 | 1,616 |
| 7 | IL18 | 0.769 | 2,498 | IL23R | 0.739 | 943 |
| 8 | OCADUSERTIB | 0.762 | 0 | NOD1 | 0.613 | 3,427 |
| 9 | GSDMB | 0.757 | 162 | IL1A | 0.710 | 1,087 |
| 10 | IL17C | 0.755 | 83 | TLR5 | 0.688 | 1,213 |
| 11 | CARD9 | 0.754 | 500 | CASP1 | 0.635 | 2,092 |
| 12 | TAB2 | 0.750 | 165 | TNFRSF1A | 0.713 | 838 |
| 13 | FONTOLIZUMAB | 0.740 | 12 | MURAMYLDIPEPTIDE | 0.625 | 2,138 |
| 14 | autoinflammation, panniculitis, and dermatosis syndrome, autosomal recessive | 0.740 | 37 | CARD9 | 0.754 | 500 |
| 15 | IL17RC | 0.739 | 38 | TNFAIP3 | 0.783 | 385 |

### 2. colorectal neoplasm

**7,729 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | colorectal neoplasm *(selected)* | 1.000 | 7,729 | colorectal carcinoma | 0.823 | 3,600 |
| 2 | colon adenoma | 0.938 | 255 | colorectal cancer | 0.712 | 5,354 |
| 3 | adenomatous colon polyp | 0.901 | 28 | colorectal adenoma | 0.861 | 1,068 |
| 4 | rectal neoplasm | 0.885 | 425 | rectal cancer | 0.815 | 1,063 |
| 5 | intestinal neoplasm | 0.870 | 207 | malignant colon neoplasm | 0.718 | 2,196 |
| 6 | tubular adenoma | 0.864 | 254 | adenoma | 0.694 | 2,298 |
| 7 | colorectal adenoma | 0.861 | 1,068 | rectal neoplasm | 0.885 | 425 |
| 8 | sessile serrated polyp | 0.851 | 13 | colonic neoplasm | 0.675 | 2,575 |
| 9 | benign neoplasm of large intestine | 0.848 | 18 | colon adenoma | 0.938 | 255 |
| 10 | tubulovillous adenoma | 0.845 | 104 | polyp of large intestine | 0.811 | 508 |
| 11 | hyperplastic polyp | 0.842 | 372 | classic familial adenomatous polyposis | 0.802 | 503 |
| 12 | villous adenoma | 0.841 | 145 | hyperplastic polyp | 0.842 | 372 |
| 13 | rectosigmoid carcinoma | 0.830 | 22 | colorectal adenocarcinoma | 0.777 | 575 |
| 14 | neoplastic polyp | 0.824 | 35 | polyp | 0.690 | 1,028 |
| 15 | colorectal carcinoma | 0.823 | 3,600 | tubular adenoma | 0.864 | 254 |

### 3. PCSK9

**17,544 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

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

### 4. TP53

**361,916 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | TP53 *(selected)* | 1.000 | 361,916 | BIRC5 | 0.800 | 11,628 |
| 2 | BCL2L2 | 0.880 | 492 | MKI67 | 0.730 | 23,629 |
| 3 | MDM4 | 0.872 | 4,129 | ATM | 0.719 | 26,393 |
| 4 | DINACICLIB | 0.853 | 637 | MDM4 | 0.872 | 4,129 |
| 5 | CIP2A | 0.842 | 452 | CDKN1B | 0.822 | 5,675 |
| 6 | BOK-AS1 | 0.835 | 9 | E2F1 | 0.765 | 10,284 |
| 7 | MINNELIDE | 0.835 | 111 | CDKN2B | 0.831 | 4,812 |
| 8 | CDKN2B | 0.831 | 4,812 | GADD45A | 0.829 | 4,477 |
| 9 | PRIMA1 | 0.831 | 354 | FBXW7 | 0.776 | 6,513 |
| 10 | GADD45A | 0.829 | 4,477 | RBL1 | 0.826 | 1,532 |
| 11 | LINP1 | 0.828 | 180 | RRM2 | 0.777 | 1,992 |
| 12 | INPP4B | 0.827 | 395 | HOTAIR | 0.721 | 3,329 |
| 13 | RBL1 | 0.826 | 1,532 | DINACICLIB | 0.853 | 637 |
| 14 | FIMEPINOSTAT | 0.825 | 213 | BCL2L2 | 0.880 | 492 |
| 15 | FBXO22 | 0.824 | 196 | NUTLIN-3 | 0.730 | 1,629 |

### 5. ATORVASTATIN

**31,214 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | ATORVASTATIN *(selected)* | 1.000 | 31,214 | PRAVASTATIN | 0.951 | 5,174 |
| 2 | PRAVASTATIN | 0.951 | 5,174 | SIMVASTATIN | 0.829 | 9,312 |
| 3 | LOVASTATIN | 0.845 | 3,689 | ROSUVASTATIN | 0.842 | 7,457 |
| 4 | ROSUVASTATIN | 0.842 | 7,457 | LOVASTATIN | 0.845 | 3,689 |
| 5 | CERIVASTATIN | 0.840 | 917 | FLUVASTATIN | 0.820 | 3,426 |
| 6 | PRAVASTATIN SODIUM | 0.833 | 55 | familial hypercholesterolemia | 0.762 | 5,400 |
| 7 | SIMVASTATIN | 0.829 | 9,312 | EZETIMIBE | 0.799 | 3,373 |
| 8 | FLUVASTATIN | 0.820 | 3,426 | PITAVASTATIN | 0.814 | 2,298 |
| 9 | ROSUVASTATIN CALCIUM | 0.815 | 88 | CERIVASTATIN | 0.840 | 917 |
| 10 | PITAVASTATIN | 0.814 | 2,298 | HMGCR | 0.658 | 5,416 |
| 11 | PITAVASTATIN CALCIUM | 0.806 | 21 | CHOLESTEROL | 0.561 | 16,318 |
| 12 | DALVASTATIN | 0.804 | 5 | EVOLOCUMAB | 0.773 | 1,061 |
| 13 | EZETIMIBE | 0.799 | 3,373 | Hypercholesterolemia | 0.615 | 5,221 |
| 14 | BEMPEDOIC ACID | 0.787 | 482 | APOB | 0.673 | 2,487 |
| 15 | EVOLOCUMAB | 0.773 | 1,061 | PCSK9 | 0.672 | 2,466 |

### 6. METFORMIN

**95,787 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | METFORMIN *(selected)* | 1.000 | 95,787 | type 2 diabetes mellitus | 0.757 | 53,641 |
| 2 | TRELAGLIPTIN | 0.778 | 104 | INS | 0.686 | 50,740 |
| 3 | LINAGLIPTIN | 0.772 | 2,118 | hyperinsulinism | 0.763 | 8,067 |
| 4 | ALBIGLUTIDE | 0.767 | 881 | DEXTROSE | 0.621 | 58,233 |
| 5 | GLICLAZIDE | 0.765 | 2,262 | LIRAGLUTIDE | 0.747 | 6,149 |
| 6 | BIGUANIDE | 0.764 | 4,679 | BIGUANIDE | 0.764 | 4,679 |
| 7 | hyperinsulinism | 0.763 | 8,067 | EMPAGLIFLOZIN | 0.752 | 4,601 |
| 8 | TOLAZAMIDE | 0.761 | 112 | metabolic syndrome | 0.633 | 21,493 |
| 9 | type 2 diabetes mellitus | 0.757 | 53,641 | SLC5A2 | 0.674 | 10,894 |
| 10 | METFORMIN HYDROCHLORIDE | 0.755 | 1,660 | THIAZOLIDINEDIONE | 0.748 | 3,179 |
| 11 | SAXAGLIPTIN HYDROCHLORIDE | 0.753 | 9 | prediabetes syndrome | 0.700 | 5,374 |
| 12 | EMPAGLIFLOZIN | 0.752 | 4,601 | LINAGLIPTIN | 0.772 | 2,118 |
| 13 | TASPOGLUTIDE | 0.750 | 115 | GLICLAZIDE | 0.765 | 2,262 |
| 14 | THIAZOLIDINEDIONE | 0.748 | 3,179 | GLP1R | 0.626 | 10,861 |
| 15 | TOFOGLIFLOZIN | 0.748 | 416 | SITAGLIPTIN | 0.671 | 5,279 |

### 7. ADALIMUMAB

**24,021 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | ADALIMUMAB *(selected)* | 1.000 | 24,021 | ETANERCEPT | 0.927 | 9,245 |
| 2 | CERTOLIZUMAB | 0.948 | 3,864 | INFLIXIMAB | 0.849 | 15,080 |
| 3 | ETANERCEPT | 0.927 | 9,245 | GOLIMUMAB | 0.919 | 5,207 |
| 4 | GOLIMUMAB | 0.919 | 5,207 | CERTOLIZUMAB | 0.948 | 3,864 |
| 5 | CERTOLIZUMAB PEGOL | 0.881 | 1,788 | USTEKINUMAB | 0.843 | 5,516 |
| 6 | GUSELKUMAB | 0.873 | 1,548 | VEDOLIZUMAB | 0.832 | 2,985 |
| 7 | RISANKIZUMAB | 0.869 | 1,394 | SECUKINUMAB | 0.821 | 3,196 |
| 8 | INFLIXIMAB | 0.849 | 15,080 | CERTOLIZUMAB PEGOL | 0.881 | 1,788 |
| 9 | USTEKINUMAB | 0.843 | 5,516 | psoriatic arthritis | 0.762 | 5,127 |
| 10 | IXEKIZUMAB | 0.834 | 1,955 | GUSELKUMAB | 0.873 | 1,548 |
| 11 | VEDOLIZUMAB | 0.832 | 2,985 | IXEKIZUMAB | 0.834 | 1,955 |
| 12 | SECUKINUMAB | 0.821 | 3,196 | RISANKIZUMAB | 0.869 | 1,394 |
| 13 | EFALIZUMAB | 0.811 | 355 | TOFACITINIB | 0.768 | 3,459 |
| 14 | MIRIKIZUMAB | 0.807 | 319 | Crohn disease | 0.682 | 7,793 |
| 15 | TILDRAKIZUMAB | 0.797 | 722 | psoriasis | 0.688 | 7,120 |

### 8. RFX4-AS1

**5 papers** in both runs · 14 → 6 selectable · 14 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | RFX4-AS1 *(selected)* | 1.000 | 5 | colorectal cancer | 0.762 | 5 |
| 2 | rectosigmoid junction neoplasm | 0.899 | 0 | colorectal carcinoma | 0.700 | 4 |
| 3 | cecum cancer | 0.897 | 0 | SEPTIN9 | 0.699 | 2 |
| 4 | benign neoplasm of large intestine | 0.895 | 0 | tubulovillous adenoma | 0.733 | 1 |
| 5 | colorectal adenosquamous carcinoma | 0.881 | 0 | colorectal neoplasm | 0.716 | 1 |
| 6 | cecum carcinoma | 0.881 | 0 | tubular adenoma | 0.701 | 1 |
| 7 | sigmoid neoplasm | 0.880 | 0 | — | — | — |
| 8 | rectosigmoid junction cancer | 0.874 | 0 | — | — | — |
| 9 | rectum mucinous adenocarcinoma | 0.874 | 0 | — | — | — |
| 10 | colorectal signet ring cell carcinoma | 0.874 | 0 | — | — | — |
| 11 | rectosigmoid adenocarcinoma | 0.863 | 0 | — | — | — |
| 12 | rectum carcinoma in situ | 0.863 | 0 | — | — | — |
| 13 | cecum adenocarcinoma | 0.863 | 0 | — | — | — |
| 14 | villous adenocarcinoma | 0.853 | 0 | — | — | — |
| 15 | rectum adenoma | 0.852 | 0 | — | — | — |

### 9. NOD2 diseases

**12,770 papers** in both runs · 15 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | autoinflammation, panniculitis, and dermatosis syndrome, autosomal recessive | 0.740 | 37 | inflammatory bowel disease | 0.709 | 4,395 |
| 2 | inflammatory bowel disease (infantile ulcerative colitis) 31, autosomal recessive | 0.738 | 2 | Crohn disease | 0.670 | 4,714 |
| 3 | inflammatory bowel disease 1 | 0.735 | 18 | bacterial infectious disease | 0.533 | 2,192 |
| 4 | inflammatory bowel disease 10 | 0.712 | 4 | ulcerative colitis | 0.503 | 2,991 |
| 5 | inflammatory bowel disease | 0.709 | 4,395 | intestinal disorder | 0.598 | 650 |
| 6 | Yao syndrome | 0.708 | 47 | Salmonella Infections | 0.659 | 299 |
| 7 | A20 haploinsufficiency | 0.698 | 22 | Blau syndrome | 0.568 | 534 |
| 8 | periodic fever-infantile enterocolitis-autoinflammatory syndrome | 0.687 | 9 | Chronic colitis | 0.587 | 261 |
| 9 | inflammatory bowel disease 5 | 0.682 | 11 | enterocolitis | 0.568 | 163 |
| 10 | Crohn disease | 0.670 | 4,714 | chronic granulomatous disease | 0.544 | 193 |
| 11 | ectodermal dysplasia and immune deficiency | 0.663 | 6 | cryopyrin-associated periodic syndrome | 0.522 | 239 |
| 12 | inflammatory bowel disease 25 | 0.662 | 3 | indeterminate colitis | 0.576 | 132 |
| 13 | Crohn ileitis | 0.659 | 30 | familial cold autoinflammatory syndrome | 0.573 | 128 |
| 14 | Salmonella Infections | 0.659 | 299 | Yao syndrome | 0.708 | 47 |
| 15 | STING-associated vasculopathy with onset in infancy | 0.645 | 47 | autoinflammation, panniculitis, and dermatosis syndrome, autosomal recessive | 0.740 | 37 |

### 10. Colorectal neoplasm targets

**7,729 papers** in both runs · 15 → 15 selectable · 7 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | RFX4-AS1 | 0.716 | 1 | CEACAM5 | 0.618 | 464 |
| 2 | LINC00709 | 0.684 | 0 | MSH2 | 0.587 | 372 |
| 3 | LINC01630 | 0.658 | 0 | MLH1 | 0.558 | 479 |
| 4 | RNF43 | 0.649 | 48 | MSH6 | 0.597 | 283 |
| 5 | GUCY2C | 0.642 | 11 | PMS2 | 0.561 | 231 |
| 6 | KRT8P7 | 0.641 | 0 | SEPTIN9 | 0.598 | 83 |
| 7 | CEACAM5 | 0.618 | 464 | MUTYH | 0.567 | 89 |
| 8 | MIR4673 | 0.615 | 0 | RNF43 | 0.649 | 48 |
| 9 | MACC1 | 0.613 | 14 | CDX2 | 0.509 | 118 |
| 10 | UBE2FP1 | 0.605 | 0 | NDRG4 | 0.535 | 65 |
| 11 | MKX-AS1 | 0.603 | 0 | KRT20 | 0.574 | 48 |
| 12 | SEPTIN9 | 0.598 | 83 | POLE | 0.502 | 80 |
| 13 | MSH6 | 0.597 | 283 | PMS1 | 0.507 | 41 |
| 14 | CASP3P1 | 0.588 | 0 | MACC1 | 0.613 | 14 |
| 15 | MSH2 | 0.587 | 372 | GUCY2C | 0.642 | 11 |

### 11. PCSK9 diseases

**17,544 papers** in both runs · 15 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | homozygous familial hypercholesterolemia | 0.816 | 477 | familial hypercholesterolemia | 0.774 | 6,852 |
| 2 | familial hypercholesterolemia | 0.774 | 6,852 | Hypercholesterolemia | 0.708 | 5,368 |
| 3 | hyperlipoproteinemia | 0.738 | 164 | atherosclerosis | 0.594 | 8,127 |
| 4 | hypobetalipoproteinemia | 0.738 | 171 | coronary atherosclerosis | 0.733 | 1,023 |
| 5 | coronary atherosclerosis | 0.733 | 1,023 | homozygous familial hypercholesterolemia | 0.816 | 477 |
| 6 | Combined hyperlipidemia | 0.731 | 241 | metabolic syndrome | 0.580 | 5,629 |
| 7 | sitosterolemia | 0.717 | 180 | carotid atherosclerosis | 0.711 | 425 |
| 8 | arcus senilis | 0.717 | 149 | hypertriglyceridemia | 0.584 | 1,530 |
| 9 | carotid atherosclerosis | 0.711 | 425 | xanthoma | 0.653 | 566 |
| 10 | aortic atherosclerosis | 0.711 | 89 | Combined hyperlipidemia | 0.731 | 241 |
| 11 | Hypercholesterolemia | 0.708 | 5,368 | inherited lipid metabolism disorder | 0.529 | 1,307 |
| 12 | hyperlipoproteinemia type 3 | 0.696 | 151 | hypobetalipoproteinemia | 0.738 | 171 |
| 13 | hypoalphalipoproteinemia | 0.692 | 34 | hyperlipoproteinemia | 0.738 | 164 |
| 14 | familial lipoprotein lipase deficiency | 0.689 | 93 | sitosterolemia | 0.717 | 180 |
| 15 | hyperlipidemia due to hepatic triglyceride lipase deficiency | 0.687 | 6 | arcus senilis | 0.717 | 149 |

### 12. PCSK9 + COG2

**525 papers** in both runs · 13 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | PCSK9 *(selected)* | 0.972 | 525 | EVOLOCUMAB | 0.892 | 235 |
| 2 | BEMPEDOIC ACID | 0.919 | 75 | ALIROCUMAB | 0.889 | 223 |
| 3 | COG2 *(selected)* | 0.916 | 525 | APOB | 0.820 | 347 |
| 4 | LOMITAPIDE | 0.902 | 55 | familial hypercholesterolemia | 0.804 | 384 |
| 5 | INCLISIRAN | 0.897 | 147 | EZETIMIBE | 0.831 | 273 |
| 6 | NPC1L1 | 0.897 | 88 | INCLISIRAN | 0.897 | 147 |
| 7 | homozygous familial hypercholesterolemia | 0.894 | 76 | Hypercholesterolemia | 0.767 | 330 |
| 8 | EVINACUMAB | 0.892 | 48 | LDLR | 0.718 | 441 |
| 9 | EVOLOCUMAB | 0.892 | 235 | CHOLESTEROL | 0.674 | 514 |
| 10 | LERODALCIBEP | 0.889 | 12 | atherosclerosis | 0.680 | 382 |
| 11 | ALIROCUMAB | 0.889 | 223 | NPC1L1 | 0.897 | 88 |
| 12 | INCLISIRAN SODIUM | 0.870 | 8 | BEMPEDOIC ACID | 0.919 | 75 |
| 13 | RECATICIMAB | 0.865 | 1 | homozygous familial hypercholesterolemia | 0.894 | 76 |
| 14 | TAFOLECIMAB | 0.864 | 10 | LPA | 0.850 | 90 |
| 15 | OBICETRAPIB | 0.862 | 20 | CETP | 0.799 | 96 |

### 13. PCSK9, 2020–2024

**8,775 papers** in both runs · 14 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | PCSK9 *(selected)* | 1.000 | 8,775 | EVOLOCUMAB | 0.868 | 1,567 |
| 2 | EVOLOCUMAB | 0.868 | 1,567 | familial hypercholesterolemia | 0.774 | 3,571 |
| 3 | NPC1L1 | 0.863 | 508 | ALIROCUMAB | 0.861 | 1,440 |
| 4 | ALIROCUMAB | 0.861 | 1,440 | EZETIMIBE | 0.785 | 2,574 |
| 5 | INCLISIRAN | 0.861 | 865 | APOB | 0.750 | 2,705 |
| 6 | LOMITAPIDE | 0.840 | 253 | INCLISIRAN | 0.861 | 865 |
| 7 | BEMPEDOIC ACID | 0.834 | 574 | LDLR | 0.689 | 3,803 |
| 8 | homozygous familial hypercholesterolemia | 0.816 | 262 | Hypercholesterolemia | 0.708 | 2,862 |
| 9 | EVINACUMAB | 0.815 | 263 | NPC1L1 | 0.863 | 508 |
| 10 | LERODALCIBEP | 0.800 | 24 | CHOLESTEROL | 0.602 | 6,936 |
| 11 | COG2 | 0.796 | 334 | BEMPEDOIC ACID | 0.834 | 574 |
| 12 | INCLISIRAN SODIUM | 0.792 | 33 | atherosclerosis | 0.594 | 4,490 |
| 13 | PLTP | 0.789 | 87 | LPA | 0.771 | 625 |
| 14 | RECATICIMAB | 0.787 | 8 | CETP | 0.754 | 683 |
| 15 | EZETIMIBE | 0.785 | 2,574 | ATORVASTATIN | 0.672 | 1,405 |

### 14. NOD2 diseases, 2020–2024

**5,203 papers** in both runs · 15 → 15 selectable · 1 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | autoinflammation, panniculitis, and dermatosis syndrome, autosomal recessive | 0.740 | 23 | inflammatory bowel disease | 0.709 | 1,840 |
| 2 | inflammatory bowel disease (infantile ulcerative colitis) 31, autosomal recessive | 0.738 | 0 | Crohn disease | 0.670 | 1,622 |
| 3 | inflammatory bowel disease 1 | 0.735 | 10 | bacterial infectious disease | 0.533 | 998 |
| 4 | inflammatory bowel disease 10 | 0.712 | 1 | ulcerative colitis | 0.503 | 1,272 |
| 5 | inflammatory bowel disease | 0.709 | 1,840 | intestinal disorder | 0.598 | 324 |
| 6 | Yao syndrome | 0.708 | 36 | Salmonella Infections | 0.659 | 139 |
| 7 | A20 haploinsufficiency | 0.698 | 16 | Blau syndrome | 0.568 | 199 |
| 8 | periodic fever-infantile enterocolitis-autoinflammatory syndrome | 0.687 | 8 | Chronic colitis | 0.587 | 134 |
| 9 | inflammatory bowel disease 5 | 0.682 | 1 | Yao syndrome | 0.708 | 36 |
| 10 | Crohn disease | 0.670 | 1,622 | cryopyrin-associated periodic syndrome | 0.522 | 132 |
| 11 | ectodermal dysplasia and immune deficiency | 0.663 | 3 | enterocolitis | 0.568 | 77 |
| 12 | inflammatory bowel disease 25 | 0.662 | 3 | chronic granulomatous disease | 0.544 | 85 |
| 13 | Crohn ileitis | 0.659 | 11 | familial cold autoinflammatory syndrome | 0.573 | 62 |
| 14 | Salmonella Infections | 0.659 | 139 | autoinflammation, panniculitis, and dermatosis syndrome, autosomal recessive | 0.740 | 23 |
| 15 | STING-associated vasculopathy with onset in infancy | 0.645 | 34 | autoinflammatory syndrome | 0.503 | 105 |

### 15. PCSK9 historical step 1

Both runs selected PCSK9 + evolocumab.

**2,894 papers** in both runs · 13 → 15 selectable · 0 → 0 with zero papers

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

### 16. PCSK9 historical step 2

Both runs selected PCSK9 + evolocumab + inclisiran.

**817 papers** in both runs · 12 → 15 selectable · 0 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | EVOLOCUMAB *(selected)* | 0.981 | 817 | ALIROCUMAB | 0.959 | 742 |
| 2 | INCLISIRAN *(selected)* | 0.976 | 817 | EZETIMIBE | 0.879 | 592 |
| 3 | ALIROCUMAB | 0.959 | 742 | BEMPEDOIC ACID | 0.912 | 341 |
| 4 | PCSK9 *(selected)* | 0.942 | 817 | familial hypercholesterolemia | 0.799 | 627 |
| 5 | LOMITAPIDE | 0.936 | 126 | APOB | 0.782 | 478 |
| 6 | EVINACUMAB | 0.917 | 155 | EVINACUMAB | 0.917 | 155 |
| 7 | BEMPEDOIC ACID | 0.912 | 341 | LDLR | 0.727 | 561 |
| 8 | homozygous familial hypercholesterolemia | 0.906 | 107 | LOMITAPIDE | 0.936 | 126 |
| 9 | LERODALCIBEP | 0.897 | 36 | Hypercholesterolemia | 0.704 | 516 |
| 10 | INCLISIRAN SODIUM | 0.891 | 26 | ATORVASTATIN | 0.747 | 340 |
| 11 | RECATICIMAB | 0.880 | 7 | CHOLESTEROL | 0.650 | 794 |
| 12 | EZETIMIBE | 0.879 | 592 | homozygous familial hypercholesterolemia | 0.906 | 107 |
| 13 | BMS-962476 | 0.878 | 9 | NPC1L1 | 0.850 | 127 |
| 14 | FROVOCIMAB | 0.876 | 10 | LPA | 0.792 | 179 |
| 15 | ONGERICIMAB | 0.874 | 5 | ANGPTL3 | 0.779 | 190 |

### 17. PCSK9 historical step 3

Both runs selected PCSK9 + evolocumab + inclisiran + alirocumab.

**742 papers** in both runs · 11 → 15 selectable · 0 → 0 with zero papers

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

### 18. PCSK9 historical step 4

Both runs selected PCSK9 + evolocumab + inclisiran + alirocumab + lomitapide.

**120 papers** in both runs · 10 → 15 selectable · 4 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | INCLISIRAN *(selected)* | 0.985 | 120 | EZETIMIBE | 0.895 | 116 |
| 2 | EVOLOCUMAB *(selected)* | 0.980 | 120 | EVINACUMAB | 0.938 | 87 |
| 3 | ALIROCUMAB *(selected)* | 0.978 | 120 | BEMPEDOIC ACID | 0.925 | 82 |
| 4 | LOMITAPIDE *(selected)* | 0.954 | 120 | homozygous familial hypercholesterolemia | 0.925 | 67 |
| 5 | EVINACUMAB | 0.938 | 87 | familial hypercholesterolemia | 0.799 | 114 |
| 6 | BEMPEDOIC ACID | 0.925 | 82 | APOB | 0.793 | 114 |
| 7 | homozygous familial hypercholesterolemia | 0.925 | 67 | ANGPTL3 | 0.795 | 86 |
| 8 | PCSK9 *(selected)* | 0.922 | 120 | LDLR | 0.739 | 110 |
| 9 | LERODALCIBEP | 0.911 | 12 | MIPOMERSEN | 0.806 | 72 |
| 10 | INCLISIRAN SODIUM | 0.907 | 5 | NPC1L1 | 0.852 | 47 |
| 11 | BMS-962476 | 0.896 | 0 | Hypercholesterolemia | 0.706 | 101 |
| 12 | RECATICIMAB | 0.895 | 0 | ATORVASTATIN | 0.760 | 68 |
| 13 | EZETIMIBE | 0.895 | 116 | CHOLESTEROL | 0.666 | 119 |
| 14 | FROVOCIMAB | 0.894 | 0 | LIPG | 0.798 | 47 |
| 15 | ONGERICIMAB | 0.889 | 0 | LPA | 0.792 | 48 |

### 19. PCSK9 historical step 5

Both runs selected PCSK9 + evolocumab + inclisiran + alirocumab + lomitapide + evinacumab.

**87 papers** in both runs · 9 → 15 selectable · 4 → 0 with zero papers

| Rank | Before | Cosine | Papers | After | Cosine | Papers |
| ---: | --- | ---: | ---: | --- | ---: | ---: |
| 1 | INCLISIRAN *(selected)* | 0.986 | 87 | EZETIMIBE | 0.900 | 83 |
| 2 | EVOLOCUMAB *(selected)* | 0.978 | 87 | BEMPEDOIC ACID | 0.932 | 63 |
| 3 | ALIROCUMAB *(selected)* | 0.976 | 87 | homozygous familial hypercholesterolemia | 0.936 | 60 |
| 4 | LOMITAPIDE *(selected)* | 0.964 | 87 | APOB | 0.801 | 83 |
| 5 | EVINACUMAB *(selected)* | 0.952 | 87 | familial hypercholesterolemia | 0.799 | 83 |
| 6 | homozygous familial hypercholesterolemia | 0.936 | 60 | ANGPTL3 | 0.810 | 76 |
| 7 | BEMPEDOIC ACID | 0.932 | 63 | LDLR | 0.746 | 81 |
| 8 | LERODALCIBEP | 0.922 | 8 | MIPOMERSEN | 0.822 | 46 |
| 9 | INCLISIRAN SODIUM | 0.917 | 5 | NPC1L1 | 0.857 | 39 |
| 10 | PCSK9 *(selected)* | 0.915 | 87 | LIPG | 0.811 | 44 |
| 11 | BMS-962476 | 0.908 | 0 | Hypercholesterolemia | 0.709 | 76 |
| 12 | RECATICIMAB | 0.906 | 0 | CHOLESTEROL | 0.680 | 86 |
| 13 | FROVOCIMAB | 0.906 | 0 | ATORVASTATIN | 0.760 | 48 |
| 14 | EZETIMIBE | 0.900 | 83 | PRAVASTATIN | 0.783 | 38 |
| 15 | ONGERICIMAB | 0.898 | 0 | LPA | 0.793 | 35 |

[Before results](../26.12-before/results.json) · [After results](results.json) · [Checks](validation.json) · [Comparison data](comparison.json) · [Raw GraphQL requests and responses](requests.jsonl)
