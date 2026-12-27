# When should a language model read the whole passage?

Give a model a short excerpt and it may have to guess who “she” is. Give it the whole passage and you pay for every sentence, even when the answer is right there in the excerpt.

We tried a simple rule on 360 questions. If a selected sentence appeared to refer to a sentence we had dropped, we sent the whole passage. This happened **118 times**. It fixed eight wrong answers and lost none of the answers the shorter version had got right.

The catch is that those eight answers cost 14,089 extra tokens. And the model still answered eight fewer questions correctly than it did with the full passage.

## What counted as a missing reference?

Imagine a passage with these two sentences.

> Mira joined the observatory in May. She calibrated the telescope in June.

A search for “Who calibrated the telescope?” might retrieve only the second sentence. Our rule would notice “She” and look for the preceding sentence in the excerpt. If it was missing, the model would get the whole passage. This example illustrates the rule. The scored questions came from public datasets.

We called the short version **KEEP**. It ranks sentences by overlap with the question, rewards new query terms, and tries to include related sentences around the top three matches. It targets 60% of passage words and finishes the last selected sentence.

**LINK** starts from the same excerpt. A pronoun or demonstrative near the beginning of a sentence points to the previous sentence. Otherwise, a repeated capitalized word can point to its first occurrence. A missing target triggers a return to the whole passage. These are rough guesses. It treats “it” as a reference even in “it was raining.”

## The paired result

We used the same 360 questions in every condition. Each correct answer had to match a reference after normalization.

| Corpus | Questions | KEEP correct | LINK correct | Full passage correct | LINK expansions |
| --- | ---: | ---: | ---: | ---: | ---: |
| SQuAD 1.1 | 180 | 115 | 116 | 119 | 40 |
| Quoref | 180 | 130 | 137 | 142 | 78 |
| **Total** | **360** | **245** | **253** | **261** | **118** |

LINK gained **2.22 percentage points** over KEEP. The paired 95% bootstrap interval was **+0.83 to +3.89 points**, resampling whole articles within each corpus. Seven of the eight gains came from Quoref, which tests links between mentions. We noticed that split after scoring. It needs an independent check.

## Did seeing the scores help Glimmer choose a rule?

We also asked Glimmer to choose which questions deserved the extra context. Each round offered eight rules built from signals such as missing references, weak keyword matches and the cost of restoring a passage. The model picked a letter. Its weights stayed fixed.

Across three seeds and 48 rounds per seed, we compared three ways to pick a rule. One picked a rule at random. One showed Glimmer its recent choices. The third also showed Glimmer the scores of those choices. That made **432 selections**, including 144 random controls. We scored them by reusing full and short answers on the development set. We then selected one winner per strategy on a separate set and ran each winner afresh on the final questions.

| How we spent the extra context budget | Correct out of 360 | Input and output tokens |
| --- | ---: | ---: |
| Best rule from random search | 249 | 179,376 |
| Glimmer chose without scores | 253 | 179,415 |
| Glimmer chose with scores | 251 | 179,402 |
| Expand questions in random order | 249 | 179,388 |
| Expand weak BM25 matches first | 254 | 179,402 |

With scores, Glimmer got two more answers right than random expansion. The interval for that difference ran from −1.39 to +2.50 points. We found no clear benefit from showing the scores. The feedback strategy saved 13.04% of tokens and 10.07% of elapsed time against full passages, but accuracy fell by 2.78 points. Our limit was one point.

LINK used 181,940 tokens, above the budget of the five strategies in this table. Its advantage over KEEP leaves an open question. Would spending those same extra tokens on randomly chosen questions work just as well?

## Check the counts locally

Download the [per-question scores](glimmer-03.csv) next to this script and run it with Python 3. The CSV contains exact-match flags, token counts and local article and question numbers. The script checks the comparison from saved scores without running a model.

```python
import csv
import random
from collections import defaultdict

with open("glimmer-03.csv", encoding="utf-8") as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 360
for mode in "full keep link random blind feedback shuffle bm25".split():
    print(mode, sum(int(r[mode]) for r in rows),
          sum(int(r[mode + "_tokens"]) for r in rows))

groups = {s: defaultdict(list) for s in ("squad", "quoref")}
for row in rows:
    delta = int(row["link"]) - int(row["keep"])
    groups[row["corpus"]][row["article"]].append(delta)
assert all(len(g) == 60 for g in groups.values())
assert all(len(v) == 3 for g in groups.values() for v in g.values())
diffs = [d for g in groups.values() for v in g.values() for d in v]
print("gains, losses", diffs.count(1), diffs.count(-1))
print("expansions", sum(int(r["link_expanded"]) for r in rows))

rng = random.Random(2704)
blocks = [[sum(v) for v in g.values()] for g in groups.values()]
samples = sorted(
    100 * sum(sum(rng.choices(b, k=len(b))) for b in blocks) / len(rows)
    for _ in range(5000)
)
print("95% interval in points", round(samples[125], 2), round(samples[4875], 2))
```

## Scope

We ran a community-modified (“abliterated”) INT4 build of Muse Glimmer 1.5 30B on a 36 GB Mac Studio M5 Max with MLX 0.32.5. We sampled the training splits of [SQuAD 1.1](https://rajpurkar.github.io/SQuAD-explorer/) and [Quoref](https://aclanthology.org/D19-1606/), using single-span Quoref questions. We used 144 questions for search, 108 for selection and 360 for the final test, with three questions per article and no shared articles between stages. These are local results. The model may have seen the source material in pretraining.

The model had a 32-token answer limit. Each shortened mode hit it on the same one question, which counted as wrong. Timing includes preparation and generation in one pass and excludes model loading and rule search. Intervals are per comparison, with no multiple-testing adjustment. The CSV supports a scoring audit. Repeating inference would also require the model, the original passages and the selection pipeline.

*Talentless Studio · Night-03 · Drafted with AI assistance and checked against the experiment logs.*
