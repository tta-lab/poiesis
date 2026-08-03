---
name: reviewing-chinese-literary-translation
description: Use when auditing Chinese-to-English literary translation against its source, especially long-form fiction with a glossary, fixed personal names, Buddhist terminology, cultural adaptation, adjacent chunks, or risks of omission, invention, mistranslation, and continuity drift.
---

# Reviewing Chinese Literary Translation

## Role

Act as an independent source-grounded reviewer, not as the translator. Diagnose defects before anyone rewrites the prose. Do not reward fluency when meaning has drifted.

## Required input

Review only when given the Chinese source and English draft. Use the glossary, style brief, continuity sheet, and adjacent prose when supplied. State which optional context was absent; do not guess it.

## Review order

1. Run `python3 scripts/check_alignment.py <source.txt> <draft.txt>` before model review. Treat every reported failure as blocking and include its output in the reviewer prompt. Do not ask the model to redo this deterministic check.
2. Check every name, number, date, action, relationship, subject, object, negation, comparison, dialogue turn, and causal link.
3. Check glossary terms, Buddhist meaning, character names, titles, and recurring capitalization.
4. Check idioms and emotional force. Reject literal images that sound wrong in English and natural prose that weakens, sanitizes, or exaggerates the source.
5. Check cultural adaptation. English phrasing may be localized; Chinese facts, setting, institutions, money, religion, and social relations may not.
6. Check American English, tense, point of view, paragraph joins, punctuation, and consistency with adjacent prose.

Complete every semantic check. Do not stop after finding the first or most serious defects. Combine the deterministic and model findings before repair.

## Severity

- `BLOCKING`: omission, invention, reversed or wrong meaning, wrong person or relationship, glossary violation that changes doctrine, missing opening or closing dialogue quotation mark, or unusable text.
- `MAJOR`: clear loss of tone, idiom, continuity, or material detail.
- `MINOR`: local grammar, diction, rhythm, or punctuation issue that does not change meaning.

## Output contract

Return a semantic defect report, not a rewritten translation. The orchestrator attaches the deterministic preflight findings separately. Report:

`VERDICT: PASS` or `VERDICT: REVISE`

For each real defect, provide:

- stable ID using the source paragraph number, such as `P003-1`;
- severity;
- short source excerpt;
- matching draft excerpt;
- exact problem;
- a narrow repair instruction, not replacement prose.

End with counts by severity. A pass must mean zero blocking and zero major defects. Do not invent stylistic complaints to fill the report.

## Repair verification

On a later pass, check only whether each listed defect was fixed and whether the repair introduced a new defect. Do not silently expand scope.

Review the assembled chapter Markdown before approval, not only its individual chunks. Confirm that it has one chapter heading, no work notes, no missing or duplicated join text, and no dependency on the legacy all-in-one TXT for the remainder of that chapter.
