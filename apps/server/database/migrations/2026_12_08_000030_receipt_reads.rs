use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- A receipt that an AI reads from its photo (#35) is saved at once and carries
-- where it is: 'reading' while the job runs, 'check' when the AI filled it in and
-- a person has not looked at it yet, 'failed' when it could not be read. A
-- receipt a person typed or confirmed has none.

ALTER TABLE receipts ADD COLUMN read_state TEXT
    CHECK (read_state IN ('reading', 'check', 'failed'));
"#;
