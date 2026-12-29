---
name: not-found-is-a-claim
description: Before writing "we found none", "there is no official page", "no data" or "not mentioned". Use for tables, docs and page texts that report an absence.
---

# "We found none" is a claim

It is checked like any other, and for the reader it often sounds like "there is
no danger".

*Origin:* in cauce, a sister project, a table of official hazard documents
(`6d6fda3`) said «no encontramos» for places that a document it already linked
describes: three in a first review, eleven in a pass over all 64 such rows.
They were caught by a second reader.

## Before writing it

1. Search the whole document, not the chapter for your area: a plan for one
   commune may name places in another.
2. Search every document already cited, under every name of the place: without
   accents, short forms, the name of the locality around it.
3. Check the search could work: the PDF has text, the link opens the file and
   not a page about it, a word you know is there is found.
4. Look at maps and figures; their labels may not be text.

## When writing it

- Say what was searched and when: "not in these documents (read <date>)".
- A link that does not open is "not checked", never "not found".
- Never turn an absence into safety: "we found none" does not mean "there is
  none".
- In safety rules, a source you could not find is `Own`
  (`crates/thermal/tests/instructions.rs`).
