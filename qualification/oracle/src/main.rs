mod discovery;

use oracledb::{Config, OracleNumber};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = std::env::var("ARP_ORACLE_USER")?;
    let password = std::env::var("ARP_ORACLE_PASSWORD")?;
    let address = std::env::var("ARP_ORACLE_ADDRESS")?;

    let config = Config::default()
        .set_credentials(&user, &password)
        .set_connect_string(&address)?;

    let conn = oracledb::connect(config)?;

    let row = conn.query_row(
        "select user, sys_context('USERENV', 'CON_NAME') from dual",
        &[],
    )?;

    let actual_user: String = row.get(0)?;
    let actual_pdb: String = row.get(1)?;

    assert_eq!(actual_user, "ARP_QUALIFICATION");
    assert_eq!(actual_pdb, "FREEPDB1");

    println!("PASS: authenticated as {actual_user} in {actual_pdb}");

    let row = conn.query_row("select count(*) from session_privs", &[])?;

    let count: i32 = row.get(0)?;
    assert_eq!(count, 1);

    let row = conn.query_row("select privilege from session_privs", &[])?;

    let privilege: String = row.get(0)?;
    assert_eq!(privilege, "CREATE SESSION");

    println!("PASS: restricted session privileges");

    let row = conn.query_row(
        "select cast(12345678901234567890123456789012345678 as number(38)) from dual",
        &[],
    )?;

    let value: OracleNumber = row.get(0)?;
    assert_eq!(value.to_string(), "12345678901234567890123456789012345678");

    println!("PASS: exact NUMBER(38)");

    let decimal = "-12345678901234567890.123456789";
    let input: OracleNumber = decimal.parse()?;

    let row = conn.query_row("select cast(:1 as number(38,9)) from dual", &[&input])?;

    let output: OracleNumber = row.get(0)?;
    assert_eq!(output.to_string(), decimal);

    println!("PASS: exact decimal bind and fetch");

    let row = conn.query_row("select cast(12345 as number(5,-2)) from dual", &[])?;

    let value: OracleNumber = row.get(0)?;
    assert_eq!(value.to_string(), "12300");

    println!("PASS: negative numeric scale");

    let unicode = "España — 日本語 — العربية — 😀";

    let row = conn.query_row(
        "select cast(:1 as varchar2(100 char)) from dual",
        &[&unicode],
    )?;

    let output: String = row.get(0)?;
    assert_eq!(output, unicode);

    println!("PASS: Unicode bind and fetch");

    let row = conn.query_row(
        "select cast(null as number), cast('' as varchar2(20)) from dual",
        &[],
    )?;

    let number: Option<OracleNumber> = row.get(0)?;
    let text: Option<String> = row.get(1)?;

    assert!(number.is_none());
    assert!(text.is_none());

    println!("PASS: NULL and Oracle empty-string semantics");

    let row = conn.query_row("select 1.5 from dual", &[])?;

    assert!(row.get::<i32>(0).is_err());

    println!("PASS: incompatible numeric conversion rejected");

    let cursor = conn.query(
        "select cast(123.45 as number(8,2)) as amount,
                cast(12300 as number(8,-2)) as rounded
         from dual",
        &[],
    )?;

    let columns = cursor.columns();

    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].db_type(), oracledb::DB_TYPE_NUMBER);
    assert_eq!(columns[0].precision(), 8);
    assert_eq!(columns[0].scale(), 2);
    assert_eq!(columns[1].precision(), 8);
    assert_eq!(columns[1].scale(), -2);

    println!("PASS: native result metadata");

    drop(cursor);

    let cursor = conn.query(
        "select column_name, data_type, data_precision, data_scale
         from user_tab_columns
         where table_name = :1
         order by column_id",
        &[&"QUALIFICATION_FACTS"],
    )?;

    let mut observed = Vec::new();

    for result in cursor {
        let row = result?;
        let name: String = row.get(0)?;
        let native_type: String = row.get(1)?;
        let precision: Option<i32> = row.get(2)?;
        let scale: Option<i32> = row.get(3)?;

        println!("{name}: {native_type} {precision:?} {scale:?}");

        observed.push((name, native_type, precision, scale));
    }

    assert_eq!(
        observed,
        vec![
            ("ID".into(), "NUMBER".into(), Some(38), Some(0)),
            ("AMOUNT".into(), "NUMBER".into(), Some(12), Some(2)),
            ("ROUNDED".into(), "NUMBER".into(), Some(8), Some(-2)),
            ("LABEL".into(), "VARCHAR2".into(), None, None),
        ]
    );

    println!("PASS: parameterized native catalog discovery");
    println!("PASS: Oracle connectivity qualification");
    // Each query checks a specific native fact, not a normalized ARP interpretation.
    let checks = [
        (
            "columns",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_FACTS'",
            15,
        ),
        (
            "unrestricted NUMBER",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_FACTS' and column_name = \
                'UNRESTRICTED' and data_precision is null and data_scale is null",
            1,
        ),
        (
            "length semantics",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_FACTS' and ((column_name \
                = 'BYTE_LABEL' and char_used = 'B' and data_length = 40) or (column_name = 'CHAR_LABEL' \
                and char_used = 'C' and char_length = 40) or (column_name = 'NATIONAL_LABEL' and data_type \
                = 'NVARCHAR2' and char_length = 40))",
            3,
        ),
        (
            "temporal types",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_FACTS' and ((column_name \
                = 'STAMP' and data_type = 'DATE') or (column_name = 'PRECISE_STAMP' and data_type = \
                'TIMESTAMP(3)') or (column_name = 'ZONED_STAMP' and data_type = 'TIMESTAMP(6) WITH TIME \
                ZONE') or (column_name = 'LOCAL_STAMP' and data_type = 'TIMESTAMP(6) WITH LOCAL TIME \
                ZONE'))",
            4,
        ),
        (
            "virtual column",
            "select count(*) from user_tab_cols where table_name = 'NATIVE_FACTS' and column_name = \
                'DOUBLED' and virtual_column = 'YES'",
            1,
        ),
        (
            "default on null",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_FACTS' and column_name = \
                'REQUIRED_VALUE' and default_on_null = 'YES'",
            1,
        ),
        (
            "identity modes",
            "select count(*) from user_tab_identity_cols where (table_name = 'NATIVE_FACTS' and \
                generation_type = 'ALWAYS') or (table_name in ('NATIVE_IDENTITY_DEFAULT', \
                'NATIVE_IDENTITY_NULL') and generation_type = 'BY DEFAULT')",
            3,
        ),
        (
            "identity on null",
            "select count(*) from user_tab_columns where table_name = 'NATIVE_IDENTITY_NULL' and \
                column_name = 'ID' and default_on_null = 'YES'",
            1,
        ),
        (
            "foreign key",
            "select count(*) from user_constraints where constraint_name = 'NATIVE_FK' and \
                constraint_type = 'R' and delete_rule = 'SET NULL' and deferrable = 'DEFERRABLE' and \
                deferred = 'DEFERRED'",
            1,
        ),
        (
            "check states",
            "select count(*) from user_constraints where validated = 'NOT VALIDATED' and \
                ((constraint_name = 'NATIVE_CK' and status = 'ENABLED') or (constraint_name = \
                'NATIVE_DISABLED' and status = 'DISABLED'))",
            2,
        ),
        (
            "index properties",
            "select count(*) from user_indexes where (index_name = 'NATIVE_IX' and visibility = \
                'INVISIBLE') or (index_name = 'NATIVE_UNIQUE' and uniqueness = 'UNIQUE') or (index_name = \
                'NATIVE_EXPR' and index_type = 'FUNCTION-BASED NORMAL')",
            3,
        ),
        (
            "descending index",
            "select count(*) from user_ind_columns where index_name = 'NATIVE_IX' and column_position = \
                1 and descend = 'DESC'",
            1,
        ),
        (
            "sequence",
            "select count(*) from user_sequences where sequence_name = 'NATIVE_SEQ' and increment_by = \
                5 and cache_size = 20 and cycle_flag = 'N'",
            1,
        ),
        (
            "partition",
            "select count(*) from user_part_tables where table_name = 'NATIVE_PARTITION' and \
                partitioning_type = 'RANGE' and partition_count = 2",
            1,
        ),
        (
            "table comment",
            "select count(*) from user_tab_comments where table_name = 'NATIVE_FACTS' and comments = \
                'Native qualification'",
            1,
        ),
        (
            "column comment",
            "select count(*) from user_col_comments where table_name = 'NATIVE_FACTS' and column_name = \
                'CHAR_LABEL' and comments = 'Character length'",
            1,
        ),
    ];
    for (name, sql, expected) in checks {
        let row = conn.query_row(sql, &[])?;
        let count: i32 = row.get(0)?;
        assert_eq!(count, expected, "{name}");
        println!("PASS: native {name}");
    }

    let cursor = conn.query("select payload from native_long where id = :1", &[&1_i32])?;
    assert_eq!(cursor.columns()[0].db_type(), oracledb::DB_TYPE_LONG);
    drop(cursor);

    let row = conn.query_row("select payload from native_long where id = :1", &[&1_i32])?;
    let payload: String = row.get(0)?;
    assert_eq!(
        payload,
        format!("{}{}END", "A".repeat(16000), "B".repeat(16000))
    );
    let row = conn.query_row("select payload from native_long where id = :1", &[&2_i32])?;
    assert_eq!(row.get::<Option<String>>(0)?, None);
    println!("PASS: LONG exact 32003-byte payload and NULL");

    let row = conn.query_row("select payload from native_long where id = :1", &[&3_i32])?;
    let payload: String = row.get(0)?;
    assert_eq!(payload, "ñ日😀".repeat(3500));
    println!(
        "PASS: LONG exact multibyte payload ({} bytes)",
        payload.len()
    );

    let expressions = [
        ("AMOUNT", "7"),
        ("STAMP", "SYSDATE"),
        ("DOUBLED", "AMOUNT*2"),
    ];
    for (column, expected) in expressions {
        let row = conn.query_row(
            "select data_default, default_length from user_tab_cols \
                where table_name = :1 and column_name = :2",
            &[&"NATIVE_FACTS", &column],
        )?;
        let expression: String = row.get(0)?;
        let length: i32 = row.get(1)?;
        assert_eq!(expression.len(), usize::try_from(length)?);
        let normalized = expression
            .replace([' ', '\n', '\r', '\t', '"'], "")
            .to_uppercase();
        assert_eq!(normalized, expected, "{column}");
        println!("PASS: native default {column}: {expression:?} ({length} bytes)");
    }
    let row = conn.query_row(
        "select data_default from user_tab_cols where table_name = :1 and column_name = :2",
        &[&"NATIVE_FACTS", &"BYTE_LABEL"],
    )?;
    assert_eq!(row.get::<Option<String>>(0)?, None);

    for (sql, name, expected) in [
        (
            "select search_condition from user_constraints where constraint_name = :1",
            "NATIVE_CK",
            "AMOUNT>=0",
        ),
        (
            "select column_expression from user_ind_expressions where index_name = :1 and column_position = 1",
            "NATIVE_EXPR",
            "LOWER(BYTE_LABEL)",
        ),
    ] {
        let row = conn.query_row(sql, &[&name])?;
        let expression: String = row.get(0)?;
        let normalized = expression
            .replace([' ', '\n', '\r', '\t', '"'], "")
            .to_uppercase();
        assert_eq!(normalized, expected, "{name}");
        println!("PASS: native expression {name}: {expression:?}");
    }
    let row = conn.query_row(
        "select high_value, high_value_length from user_tab_partitions \
            where table_name = :1 and partition_name = :2",
        &[&"NATIVE_PARTITION", &"P_FUTURE"],
    )?;
    let boundary: String = row.get(0)?;
    let length: i32 = row.get(1)?;
    assert_eq!(boundary.len(), usize::try_from(length)?);
    assert_eq!(boundary.trim(), "MAXVALUE");
    println!("PASS: native partition boundary {boundary:?}");

    discovery::export(&conn, &actual_user, &actual_pdb)?;

    Ok(())
}
