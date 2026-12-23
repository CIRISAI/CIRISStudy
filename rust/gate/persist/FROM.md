# Where these two files came from

They are CIRISPersist's, copied byte for byte. Nothing in them was changed. They are here for one test of the gate, G7:
its checker is asked about every record file beside this crate.

| file here | file there | SHA-256 |
|---|---|---|
| `study.rs` | `src/schema/study.rs` | `99156c112be61883367f27ce3ec793bcab2abdb7d16c09f7255b69ed73c63c17` |
| `study_0.schema.json` | `src/schema/study_0.schema.json` | `5cfa42371012c68b013bade2a063f8882c75172860c02d007ebd2714b681cf26` |

- Repository: CIRISAI/CIRISPersist, which is public. Licence: AGPL-3.0-or-later, as this repository's.
- Commit: `ec5b228f04484baa41293d52518e7863a5a12be2`, tagged `v63.3.0`, of 2026-12-21. Read on 2026-12-23.
- Both files were read in full. `study.rs` is compiled here as it is, with the versions of `jsonschema`, `serde_json`
  and `sha2` that CIRISPersist's lock file names at that commit, and the features its manifest gives them.
- `study.rs` names one type from CIRISVerify. `../stand-in/` stands in for it. CIRISVerify was not copied from.
- The gate holds the two files to the digests above, and is red where one of them has changed.
- At `v63.4.0` (`9467cc9693ec4200bb3529502bb8be0f8d529335`), read on 2026-12-23, both files are the same bytes.

The schema here is CIRISPersist's copy of this repository's `format/study.schema.json`, with its own form of three of the six
additions. `design/briefs/ROWS.md`, part 2, says how the two differ.
