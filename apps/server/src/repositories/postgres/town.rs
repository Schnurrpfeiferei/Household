//! Storage of towns (#314): the decorations each person placed, as JSON. The
//! service checks every town first.

use super::*;
use crate::protocol::town::{TownLayout, TownPiece};

impl Repository {
    /// The town of `user`, if they have changed it yet.
    pub async fn town(&self, user: UserId) -> Result<Option<TownLayout>> {
        let mut tx = conn()?.begin().await?;
        let row = tx
            .query("SELECT pieces FROM towns WHERE user_id = $1")
            .bind(to_db(user.0))
            .fetch_optional()
            .await?;
        tx.commit().await?;
        let Some(row) = row else { return Ok(None) };
        let pieces: String = row.try_get("pieces")?;
        // A town the code can no longer read shows the starter town rather than failing.
        Ok(serde_json::from_str::<Vec<TownPiece>>(&pieces)
            .ok()
            .map(|pieces| TownLayout { pieces }))
    }

    /// Replaces the town of `user`.
    pub async fn set_town(&self, user: UserId, layout: &TownLayout) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        tx.query(
            "INSERT INTO towns (user_id, pieces) VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET pieces = EXCLUDED.pieces, updated_at = now()",
        )
        .bind(to_db(user.0))
        .bind(serde_json::to_string(&layout.pieces).unwrap_or_else(|_| "[]".to_owned()))
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
