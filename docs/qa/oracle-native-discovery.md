# Oracle native discovery qualification

## Baseline and evidence

The experimental qualification passed on 2026-12-30 before documentation
consolidation. The validated implementation is commit `3e8eae8`, incorporating
the correction to the multibyte LONG fixture. The contract baseline is
`7a62bba0e8f84dbc198e837baf63fc7e0d8722e1`.

| Component | Qualified version |
| --- | --- |
| Oracle Free | 23.26.4.0.0 |
| Rust | 1.101.0 |
| oracledb | 26.0.0-beta.7 |
| Database character set | AL32UTF8 |
| National character set | AL16UTF16 |

The final local run passed formatting, offline compilation, one JSON escaping
unit test, Clippy, schema setup, connectivity, native assertions, repeated
observation, independent JSON checks and Docker cleanup. This is evidence from
the isolated fixture, not a production support declaration.

## Reproduce

From the repository root, prepare the images as described in the
[QA guide](README.md), then run:

```bash
bin/check-oracle
sha256sum test-output/oracle/informative.json
git check-ignore -v test-output/oracle/informative.json
```

The runner requires Bash, Git, Docker and flock on the Linux host. It fetches
locked dependencies before offline compilation. Oracle is isolated on an
internal network with no published ports. The schema owner has CREATE SESSION
only; fixture creation uses a separate administrative session.

## Demonstrated capabilities

| Area | Evidence |
| --- | --- |
| Connectivity | Authenticated schema and PDB; restricted session privileges |
| Numeric values | Exact NUMBER(38), decimal bind/fetch, negative scale, rejected incompatible conversion |
| Strings | Unicode round trip, BYTE/CHAR/NCHAR catalog geometry, empty string and NULL semantics |
| Temporal metadata | DATE and TIMESTAMP variants with precision and time zone distinctions |
| Generated values | Identity modes, default on null, virtual columns, sequence metadata |
| Constraints | Foreign key delete rule and deferral; enabled/disabled and validation states |
| Indexes | Unique, invisible, function-based and descending index metadata |
| Partitions | Range partition metadata and MAXVALUE boundary |
| Expressions | Defaults, virtual expression, check condition and function-based index expression |
| LONG | Exact 32,003-byte ASCII and 31,500-byte multibyte payloads; SQL NULL |
| Export | Two consecutive byte-identical observations; JSON escaping and fixture reference checks |

The multibyte payload repeats ñ, 日 and 😀 3,500 times. The fixture converts
the national-character fragment explicitly before concatenation. LONG values
are fetched directly rather than through a bounded VARCHAR2 conversion.

## Experimental informative output

The schema-wide UTF-8 JSON document contains a `source` object (engine, version,
schema and PDB) and the following arrays. Counts are from the qualified fixture,
not fixed requirements for arbitrary schemas.

| Group | Rows |
| --- | ---: |
| table | 7 |
| tableComments | 7 |
| columns | 28 |
| columnComments | 26 |
| constraints | 11 |
| constraintColumns | 11 |
| referentialConstraints | 1 |
| identities | 3 |
| indexes | 7 |
| indexColumns | 8 |
| indexExpressions | 2 |
| sequences | 4 |
| partitionedTables | 1 |
| partitionKeys | 1 |
| partitions | 2 |
| Total | 119 |

Catalog field names, native identifiers and expression text are retained.
Non-null catalog values are serialized as strings, including numeric values;
SQL NULL is JSON null. Hidden generated columns are included. Volatile sequence
last values are not exported. The format is experimental and is neither the
normative physical contract nor a logical model.

The two observations use ordered queries on the same connection. The independent
Python checker rejects duplicate JSON keys, checks selected key uniqueness,
fixture-local references and UTF-8 byte lengths for non-null defaults and
partition boundaries. It is not a general schema validator. The Rust unit test
checks escaping of quotes, backslashes, control characters and Unicode.

The runner uses a nonblocking file lock, removes the previous result after
acquiring the lock, and stages the validated document in the destination
directory. After successful cleanup it renames the staged file to
`test-output/oracle/informative.json`. The qualified output had mode 0600 and
was ignored by Git. A rejected concurrent invocation does not invalidate the
active invocation's result.

## Limits and follow-up

- Repeated equality on a stable catalog does not establish a transactionally
  consistent snapshot during concurrent DDL.
- Generated identifiers are retained; equality across database recreation is
  not guaranteed.
- The checker assumes fixture-local foreign key targets. Cross-schema references,
  arbitrary schema objects and exhaustive reference integrity remain unqualified.
- LONG values beyond 32,767 bytes, other character sets and larger catalog
  expressions require further tests.
- RELY is exported but its independent semantic behavior is not qualified.
  Specialized types, additional partitioning modes and exhaustive native type
  coverage remain pending.
- Publication failure injection, interruption recovery and crash durability
  have not been qualified. Atomic rename is not a durability guarantee.
- The driver is a beta dependency isolated in the qualification workspace;
  production adoption is not decided.
- No physical provider, common type mapping, CRUD execution or cross-runtime
  semantic conformance is established by this experiment.

The next investigation must inventory native capabilities across the selected
database engines before approving a common physical representation.
