//! Experimental schema-wide native observations, not an ARP physical contract.

use oracledb::Connection;
use std::fmt::Write as _;

// Keep catalog names and exact decimal text; SQL NULL remains JSON null.
// LONG values are read directly, never through a bounded VARCHAR2 conversion.
const GROUPS: &[(&str, &str)] = &[
    (
        "table",
        "select table_name, tablespace_name, temporary, duration, partitioned, iot_type, compression \
         from user_tables order by table_name",
    ),
    (
        "tableComments",
        "select table_name, table_type, comments from user_tab_comments order by table_name",
    ),
    (
        "columns",
        "select table_name, column_name, column_id, internal_column_id, data_type, data_type_owner, \
         data_length, data_precision, data_scale, nullable, char_length, char_used, character_set_name, \
         default_length, data_default, default_on_null, identity_column, virtual_column, hidden_column, \
         user_generated, collation from user_tab_cols order by table_name, internal_column_id",
    ),
    (
        "columnComments",
        "select table_name, column_name, comments from user_col_comments order by table_name, column_name",
    ),
    (
        "constraints",
        "select table_name, constraint_name, constraint_type, status, deferrable, deferred, validated, \
         rely, generated, search_condition from user_constraints order by table_name, constraint_name",
    ),
    (
        "constraintColumns",
        "select table_name, constraint_name, column_name, position from user_cons_columns \
         order by table_name, constraint_name, position, column_name",
    ),
    (
        "referentialConstraints",
        "select table_name, constraint_name, r_owner, r_constraint_name, delete_rule \
         from user_constraints where constraint_type = 'R' order by table_name, constraint_name",
    ),
    (
        "identities",
        "select table_name, column_name, generation_type, sequence_name, identity_options \
         from user_tab_identity_cols order by table_name, column_name",
    ),
    (
        "indexes",
        "select table_name, index_name, index_type, uniqueness, visibility, status, partitioned, \
         compression from user_indexes order by table_name, index_name",
    ),
    (
        "indexColumns",
        "select table_name, index_name, column_name, column_position, column_length, char_length, descend \
         from user_ind_columns order by table_name, index_name, column_position",
    ),
    (
        "indexExpressions",
        "select table_name, index_name, column_position, column_expression \
         from user_ind_expressions order by table_name, index_name, column_position",
    ),
    (
        "sequences",
        "select sequence_name, min_value, max_value, increment_by, cycle_flag, order_flag, cache_size \
         from user_sequences order by sequence_name",
    ),
    (
        "partitionedTables",
        "select table_name, partitioning_type, subpartitioning_type, partitioning_key_count, \
         subpartitioning_key_count from user_part_tables order by table_name",
    ),
    (
        "partitionKeys",
        "select name, object_type, column_name, column_position from user_part_key_columns \
         order by name, object_type, column_position",
    ),
    (
        "partitions",
        "select table_name, partition_name, partition_position, high_value_length, high_value \
         from user_tab_partitions order by table_name, partition_position",
    ),
];

fn quoted(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0000}'..='\u{001f}' => {
                write!(output, "\\u{:04x}", u32::from(character)).expect("writing to String");
            }
            _ => output.push(character),
        }
    }
    output.push('"');
}

fn observe(
    conn: &Connection,
    schema: &str,
    pdb: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut output = String::from("{\n  \"source\": {\"engine\": \"oracle\", \"version\": ");
    quoted(&mut output, &conn.version()?.to_string());
    output.push_str(", \"schema\": ");
    quoted(&mut output, schema);
    output.push_str(", \"pdb\": ");
    quoted(&mut output, pdb);
    output.push('}');

    for &(group, sql) in GROUPS {
        output.push_str(",\n  ");
        quoted(&mut output, group);
        output.push_str(": [");
        let cursor = conn.query(sql, &[])?;
        let names: Vec<String> = cursor
            .columns()
            .iter()
            .map(|column| column.name().to_owned())
            .collect();
        let mut count = 0;
        for result in cursor {
            let row = result?;
            if count != 0 {
                output.push(',');
            }
            output.push_str("\n    {");
            for (index, name) in names.iter().enumerate() {
                if index != 0 {
                    output.push_str(", ");
                }
                quoted(&mut output, name);
                output.push_str(": ");
                match row.get::<Option<String>>(index)? {
                    Some(value) => quoted(&mut output, &value),
                    None => output.push_str("null"),
                }
            }
            output.push('}');
            count += 1;
        }
        if count != 0 {
            output.push_str("\n  ");
        }
        output.push(']');
        println!("PASS: informative {group}: {count} rows");
    }
    output.push_str("\n}\n");
    Ok(output)
}

pub fn export(
    conn: &Connection,
    schema: &str,
    pdb: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let first = observe(conn, schema, pdb)?;
    let second = observe(conn, schema, pdb)?;
    assert_eq!(first, second, "catalog observations differ");
    println!("PASS: repeated native observation is byte-identical");
    std::fs::write("/output/informative.json", first)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::quoted;

    #[test]
    fn json_escaping() {
        let mut output = String::new();
        quoted(&mut output, "\"\\\n\r\t\0\u{001f}ñ日😀");
        assert_eq!(output, r#""\"\\\u000a\u000d\u0009\u0000\u001fñ日😀""#);
    }
}
