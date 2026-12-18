//! Houses (#257, #315). A new person gets the starter furniture and a
//! furnished room. Every layout is checked against the catalog and the room;
//! any piece may be placed, so the home is furnished freely. Crafting still
//! takes the recipe's items from the pocket and adds to what is owned.

use crate::house::{
    DEFAULT_FLOOR, DEFAULT_WALLPAPER, FLOORS, PIECES, Placement, ROOM, WALLPAPERS, fits, piece_def,
};
use crate::protocol::UserId;
use crate::protocol::house::{
    CatalogPiece, CraftRequest, CraftResponse, HouseLayout, HouseResponse, OwnedPiece, Placed,
    VisitResponse,
};
use crate::protocol::world::PocketItem;
use crate::repositories::StoreError;

use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// The room a new person moves into.
pub fn starter_layout() -> HouseLayout {
    let placed = |piece: &str, x, z, turn| Placed {
        piece: piece.to_owned(),
        x,
        z,
        turn,
    };
    HouseLayout {
        wallpaper: DEFAULT_WALLPAPER.to_owned(),
        floor: DEFAULT_FLOOR.to_owned(),
        pieces: vec![
            // A bedroom corner, a kitchen along the back wall and a sitting room by the fire.
            placed("bed_double", 0, 0, 0),
            placed("dresser", 3, 0, 0),
            placed("lamp_floor", 5, 0, 0),
            placed("stove", 7, 0, 0),
            placed("workbench", 9, 0, 0),
            placed("plant_pot", 11, 0, 0),
            placed("rug_long", 8, 3, 0),
            placed("table_long", 8, 4, 0),
            placed("chair", 8, 6, 0),
            placed("chair", 10, 6, 0),
            placed("fruit_bowl", 11, 4, 0),
            placed("fireplace", 0, 6, 1),
            placed("rug_round", 2, 6, 0),
            placed("table_round", 2, 7, 0),
            placed("sofa", 2, 9, 0),
            placed("armchair", 4, 6, 0),
            placed("bookshelf", 0, 10, 0),
            placed("flower_vase", 5, 11, 0),
        ],
    }
}

pub(super) fn starter_owned() -> Vec<(String, u32)> {
    PIECES
        .iter()
        .filter(|p| p.starter > 0)
        .map(|p| (p.key.to_owned(), p.starter))
        .collect()
}

fn catalog() -> Vec<CatalogPiece> {
    PIECES
        .iter()
        .map(|p| CatalogPiece {
            key: p.key.to_owned(),
            width: p.width,
            depth: p.depth,
            rug: p.rug,
            recipe: p
                .recipe
                .iter()
                .map(|(item, count)| PocketItem {
                    item: (*item).to_owned(),
                    count: *count,
                })
                .collect(),
        })
        .collect()
}

/// Whether `layout` fits the room. Every piece of the catalog may be placed
/// (#315): the home is furnished freely, crafting only adds to what is owned.
fn valid(layout: &HouseLayout) -> bool {
    if !WALLPAPERS.contains(&layout.wallpaper.as_str()) || !FLOORS.contains(&layout.floor.as_str())
    {
        return false;
    }
    let placements: Vec<Placement<'_>> = layout
        .pieces
        .iter()
        .map(|p| Placement {
            piece: &p.piece,
            x: p.x,
            z: p.z,
            turn: p.turn,
        })
        .collect();
    fits(&placements)
}

impl HouseholdService {
    async fn house_of(&self, user: UserId) -> Result<HouseResponse> {
        let (layout, owned) = self
            .store
            .house(user, &starter_layout(), &starter_owned())
            .await?;
        Ok(HouseResponse {
            room: ROOM,
            layout,
            owned: owned
                .into_iter()
                .map(|(piece, count)| OwnedPiece { piece, count })
                .collect(),
            catalog: catalog(),
            wallpapers: WALLPAPERS.iter().map(|w| (*w).to_owned()).collect(),
            floors: FLOORS.iter().map(|f| (*f).to_owned()).collect(),
        })
    }

    /// The person's house; a new person moves into a furnished room.
    pub async fn house(&self, token: &str) -> Result<HouseResponse> {
        let user = self.authenticate(token).await?;
        self.house_of(user.id).await
    }

    /// Replaces the layout: wallpaper and floor of the lists, every piece inside
    /// the room and none on top of another (except on a rug).
    pub async fn set_house(&self, token: &str, layout: HouseLayout) -> Result<HouseResponse> {
        let user = self.authenticate(token).await?;
        if !valid(&layout) {
            return Err(ServiceError::BadRequest);
        }
        // Makes the house first, so a new person's layout has a row to go in.
        self.house_of(user.id).await?;
        self.store.set_house_layout(user.id, &layout).await?;
        self.house_of(user.id).await
    }

    /// Crafts one piece from the pocket's items.
    pub async fn craft(&self, token: &str, request: CraftRequest) -> Result<CraftResponse> {
        let user = self.authenticate(token).await?;
        let def = piece_def(&request.piece).ok_or(ServiceError::BadRequest)?;
        // Make the house (and its starter furniture) first.
        self.house_of(user.id).await?;
        if !self.store.craft(user.id, def.key, def.recipe).await? {
            return Err(ServiceError::NotEnoughMaterials);
        }
        Ok(CraftResponse {
            house: self.house_of(user.id).await?,
            pocket: self.pocket_of(user.id, &today()).await?,
        })
    }

    /// The house of `owner`, for someone who shares a household with them (or themselves).
    pub async fn visit(&self, token: &str, owner: u64) -> Result<VisitResponse> {
        let user = self.authenticate(token).await?;
        let owner = UserId(owner);
        if !self.store.shares_household(user.id, owner).await? {
            return Err(StoreError::NoSuchMember.into());
        }
        let layout = self
            .store
            .house_layout(owner)
            .await?
            .unwrap_or_else(starter_layout);
        Ok(VisitResponse { room: ROOM, layout })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_starter_room_fits() {
        assert!(valid(&starter_layout()));
    }

    #[test]
    fn any_piece_fits_but_not_outside_the_room_or_in_a_wrong_colour() {
        let mut layout = starter_layout();
        layout.pieces.push(Placed {
            piece: "sofa".to_owned(),
            x: 0,
            z: 11,
            turn: 0,
        });
        assert!(valid(&layout));
        layout.pieces.push(Placed {
            piece: "chair".to_owned(),
            x: 12,
            z: 0,
            turn: 0,
        });
        assert!(!valid(&layout));
        let mut colours = starter_layout();
        colours.wallpaper = "gold".to_owned();
        assert!(!valid(&colours));
    }
}
