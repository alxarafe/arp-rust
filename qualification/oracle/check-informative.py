"""Validate references in the isolated Oracle qualification fixture."""
import json
import sys
from pathlib import Path


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        assert key not in result, key
        result[key] = value
    return result


data = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"), object_pairs_hook=unique_object)


def keys(group, *fields):
    rows = data[group]
    result = {tuple(row[field] for field in fields) for row in rows}
    assert len(result) == len(rows), group
    return result


tables = keys("table", "TABLE_NAME")
columns = keys("columns", "TABLE_NAME", "COLUMN_NAME")
constraints = keys("constraints", "TABLE_NAME", "CONSTRAINT_NAME")
indexes = keys("indexes", "TABLE_NAME", "INDEX_NAME")
positions = keys("indexColumns", "TABLE_NAME", "INDEX_NAME", "COLUMN_POSITION")
sequences = keys("sequences", "SEQUENCE_NAME")
for group in ("columns", "constraints", "indexes", "partitions", "partitionedTables"):
    assert all((row["TABLE_NAME"],) in tables for row in data[group]), group
for group in ("columnComments", "constraintColumns", "identities", "indexColumns"):
    assert all((row["TABLE_NAME"], row["COLUMN_NAME"]) in columns for row in data[group]), group
for group in ("constraintColumns", "referentialConstraints"):
    assert all((row["TABLE_NAME"], row["CONSTRAINT_NAME"]) in constraints for row in data[group]), group
for row in data["referentialConstraints"]:
    assert row["R_OWNER"] == data["source"]["schema"]
    assert any(name == row["R_CONSTRAINT_NAME"] for _, name in constraints)
for row in data["identities"]:
    assert (row["SEQUENCE_NAME"],) in sequences
for row in data["indexColumns"]:
    assert (row["TABLE_NAME"], row["INDEX_NAME"]) in indexes
for row in data["indexExpressions"]:
    assert (row["TABLE_NAME"], row["INDEX_NAME"], row["COLUMN_POSITION"]) in positions
for group, value, length in (
    ("columns", "DATA_DEFAULT", "DEFAULT_LENGTH"),
    ("partitions", "HIGH_VALUE", "HIGH_VALUE_LENGTH"),
):
    for row in data[group]:
        if row[value] is not None:
            assert len(row[value].encode("utf-8")) == int(row[length]), row
print("PASS: informative JSON references and expression lengths")
