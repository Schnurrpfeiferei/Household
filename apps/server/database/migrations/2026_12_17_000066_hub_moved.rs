use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The Hub moved into an app of its own with its own database (#299), so the
-- server keeps only its side as an instance: online_connection, online_people
-- and online_recipe_copies.
DROP TABLE IF EXISTS
    hub_recipe_cooks, hub_recipes, hub_raid_claims, hub_raid_hits, hub_raids,
    hub_event_claims, hub_events, hub_trades, hub_gifts, hub_likes, hub_showcases,
    hub_friends, hub_friend_requests, hub_season_claims, hub_season_log,
    hub_league_results, hub_league_weeks, hub_stats, hub_households, hub_duels,
    hub_ratings, hub_teams, hub_players, hub_flags, hub_nonces, hub_instances
    CASCADE;
"#;
