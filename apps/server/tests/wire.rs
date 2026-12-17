//! Pins the JSON wire format, which old clients depend on.

use app::protocol::rest::{SendRequest, SessionResponse};
use app::protocol::{ApiError, ErrorCode, Uuid};
use serde_json::json;

#[test]
fn send_shape() {
    let request = SendRequest {
        text: "hi".into(),
        nonce: Uuid::from_u128(1),
    };
    let text = serde_json::to_string(&request).unwrap();
    assert_eq!(serde_json::from_str::<SendRequest>(&text).unwrap(), request);
}

#[test]
fn unknown_error_code_still_decodes() {
    let error: ApiError =
        serde_json::from_value(json!({"code": "from_the_future", "message": "?"})).unwrap();
    assert_eq!(error.code, ErrorCode::Unknown);
}

#[test]
fn profile_shapes() {
    use app::protocol::profile::{Profile, ProfileUpdate};
    // An update carries only what changes; an empty string removes.
    let update = ProfileUpdate {
        surname: Some(String::new()),
        ..ProfileUpdate::default()
    };
    assert_eq!(
        serde_json::to_value(update).unwrap(),
        json!({"surname": ""})
    );
    // A server may leave out what is empty, and add fields.
    let profile: Profile =
        serde_json::from_value(json!({"handle": "ada", "from_the_future": 1})).unwrap();
    assert_eq!(profile.handle.as_deref(), Some("ada"));
    assert_eq!(
        serde_json::to_value(ErrorCode::HandleTaken).unwrap(),
        json!("handle_taken")
    );
}

#[test]
fn sign_in_shapes() {
    use app::protocol::rest::{LoginRequest, RegistrationMode, ServerSettings};
    let request = LoginRequest {
        email: "a@b.c".into(),
        password: "pw".into(),
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"email": "a@b.c", "password": "pw"})
    );
    assert_eq!(
        serde_json::to_value(ServerSettings {
            registration: RegistrationMode::Invite
        })
        .unwrap(),
        json!({"registration": "invite"})
    );
}

#[test]
fn session_says_whether_the_account_is_the_admin() {
    let user = json!({"id": 1, "name": "ada"});
    let reply = json!({"user": user, "is_admin": true});
    let session: SessionResponse = serde_json::from_value(reply.clone()).unwrap();
    assert!(session.is_admin);
    assert_eq!(serde_json::to_value(&session).unwrap(), reply);

    // A server that does not say grants nothing.
    let older: SessionResponse = serde_json::from_value(json!({"user": user})).unwrap();
    assert!(!older.is_admin);
}

#[test]
fn household_shapes() {
    use app::protocol::household::{Household, Role};
    let household = json!({
        "id": 3,
        "name": "Maple Street",
        "role": "owner",
        "members": [{"id": 1, "name": "ada", "role": "owner", "first_name": "Ada", "picture": 4}],
    });
    let read: Household = serde_json::from_value(household.clone()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), household);
    // An older server sends no members.
    let older = json!({"id": 3, "name": "Maple Street", "role": "owner"});
    let read: Household = serde_json::from_value(older).unwrap();
    assert!(read.members.is_empty());
    // Members from an older server have neither a first name nor a picture.
    let bare = json!({"id": 3, "name": "Maple Street", "role": "owner",
        "members": [{"id": 1, "name": "ada", "role": "owner"}]});
    let read: Household = serde_json::from_value(bare).unwrap();
    assert_eq!(
        (read.members[0].first_name.clone(), read.members[0].picture),
        (None, None)
    );
    // A role from a newer server grants nothing.
    let newer = json!({"id": 3, "name": "Maple Street", "role": "guest"});
    let read: Household = serde_json::from_value(newer).unwrap();
    assert_eq!(read.role, Role::Member);
    for (code, wire) in [
        (ErrorCode::OwnerMustStay, "owner_must_stay"),
        (ErrorCode::NotOwner, "not_owner"),
    ] {
        assert_eq!(serde_json::to_value(code).unwrap(), json!(wire));
    }
}

#[test]
fn invite_shapes() {
    use app::protocol::rest::{CreateInviteRequest, RegisterRequest};
    // Clients without invites send neither field, and are understood.
    let older = json!({"email": "a@b.c", "password": "pw"});
    let request: RegisterRequest = serde_json::from_value(older.clone()).unwrap();
    assert_eq!(request.invite, None);
    assert_eq!(serde_json::to_value(&request).unwrap(), older);
    let invited = RegisterRequest {
        invite: Some("t".into()),
        ..request
    };
    assert_eq!(serde_json::to_value(&invited).unwrap()["invite"], "t");
    let request: CreateInviteRequest = serde_json::from_value(json!({})).unwrap();
    assert_eq!(request.valid_days, None);
    assert_eq!(
        serde_json::to_value(ErrorCode::InviteExpired).unwrap(),
        json!("invite_expired")
    );
}

#[test]
fn task_shapes() {
    use app::protocol::task::{CreateTask, Task, TaskSpace, TasksQuery};
    // Empty optional fields are left out, and a space names its household.
    let task = Task {
        id: 3,
        space: TaskSpace::Household(7),
        title: "Water".into(),
        note: None,
        due: Some("2026-12-24".into()),
        assignee: None,
        done: false,
        repeat: None,
        deleted: false,
        version: 9,
    };
    let wire = serde_json::to_value(&task).unwrap();
    assert_eq!(
        wire,
        json!({"id": 3, "space": {"kind": "household", "id": 7}, "title": "Water",
               "due": "2026-12-24", "done": false, "version": 9})
    );
    assert_eq!(serde_json::from_value::<Task>(wire).unwrap(), task);
    // A recurring task names its kind in words and leaves out what is empty;
    // a task from before recurring tasks existed still reads.
    let recurring = Task {
        repeat: Some(app::protocol::task::Repeat {
            kind: app::protocol::task::RepeatKind::Plant,
            every_days: 3,
            checked: Some("2026-03-02".into()),
            previous: None,
        }),
        ..task.clone()
    };
    assert_eq!(
        serde_json::to_value(&recurring).unwrap()["repeat"],
        json!({"kind": "plant", "every_days": 3, "checked": "2026-03-02"})
    );
    assert_eq!(
        serde_json::to_value(TaskSpace::Personal).unwrap(),
        json!({"kind": "personal"})
    );
    // A create without optional fields is understood.
    let key = "8d0c8f0e-6a58-4f4c-a0a6-0a1b2c3d4e5f";
    let create: CreateTask =
        serde_json::from_value(json!({"key": key, "space": {"kind": "personal"}, "title": "x"}))
            .unwrap();
    assert_eq!(
        (create.note, create.due, create.assignee),
        (None, None, None)
    );
    // No query asks for everything.
    assert_eq!(
        serde_json::from_value::<TasksQuery>(json!({}))
            .unwrap()
            .since,
        0
    );
    assert_eq!(
        serde_json::to_value(ErrorCode::InvalidAssignee).unwrap(),
        json!("invalid_assignee")
    );
}

#[test]
fn contact_shapes() {
    use app::protocol::contact::{Contact, ContactFields, CreateContact, call_link, email_link};
    use app::protocol::task::TaskSpace;
    // The fields sit beside the id, empty ones are left out, and a deleted
    // contact says so.
    let contact = Contact {
        id: 4,
        space: TaskSpace::Personal,
        fields: ContactFields {
            name: "Dr. Weiss".into(),
            phone: Some("+49 30 1234".into()),
            ..ContactFields::default()
        },
        deleted: false,
        version: 2,
    };
    let wire = serde_json::to_value(&contact).unwrap();
    assert_eq!(
        wire,
        json!({"id": 4, "space": {"kind": "personal"}, "name": "Dr. Weiss",
               "phone": "+49 30 1234", "deleted": false, "version": 2})
    );
    assert_eq!(serde_json::from_value::<Contact>(wire).unwrap(), contact);
    // A create with only a name is understood.
    let key = "8d0c8f0e-6a58-4f4c-a0a6-0a1b2c3d4e5f";
    let create: CreateContact =
        serde_json::from_value(json!({"key": key, "space": {"kind": "personal"}, "name": "x"}))
            .unwrap();
    assert_eq!(create.fields.phone, None);
    assert_eq!(call_link("+49 (30) 12-34"), "tel:+493012".to_owned() + "34");
    assert_eq!(email_link("a&b@example.org"), "mailto:a%26b@example.org");
    assert_eq!(
        serde_json::to_value(ErrorCode::InvalidContactEmail).unwrap(),
        json!("invalid_contact_email")
    );
}

#[test]
fn item_shapes() {
    use app::protocol::inventory::{CreateItem, Item, ItemFields, ItemProblem, matches};
    use app::protocol::task::TaskSpace;
    let item = Item {
        id: 3,
        space: TaskSpace::Personal,
        fields: ItemFields {
            name: "Drill".into(),
            place: Some("Cellar, left shelf".into()),
            quantity: 2,
            note: None,
        },
        deleted: false,
        version: 5,
    };
    let wire = serde_json::to_value(&item).unwrap();
    assert_eq!(
        wire,
        json!({"id": 3, "space": {"kind": "personal"}, "name": "Drill",
               "place": "Cellar, left shelf", "quantity": 2, "deleted": false, "version": 5})
    );
    assert_eq!(serde_json::from_value::<Item>(wire).unwrap(), item);
    let key = "8d0c8f0e-6a58-4f4c-a0a6-0a1b2c3d4e5f";
    let create: CreateItem = serde_json::from_value(
        json!({"key": key, "space": {"kind": "personal"}, "name": "x", "quantity": 1}),
    )
    .unwrap();
    assert_eq!(create.fields.place, None);
    // Every typed word has to match, in any of the three fields.
    assert!(matches(&item.fields, "drill cellar"));
    assert!(matches(&item.fields, "SHELF  drill"));
    assert!(!matches(&item.fields, "drill attic"));
    assert!(matches(&item.fields, "  "));
    let mut none = ItemFields {
        quantity: 0,
        name: "a".into(),
        ..ItemFields::default()
    };
    assert_eq!(none.tidy(), Err(ItemProblem::Quantity));
    assert_eq!(
        serde_json::to_value(ErrorCode::InvalidItemQuantity).unwrap(),
        json!("invalid_item_quantity")
    );
}

#[test]
fn note_shapes() {
    use app::protocol::note::{CreateNote, Note};
    use app::protocol::task::TaskSpace;
    // Empty fields and a false `deleted` are left out.
    let note = Note {
        id: 2,
        space: TaskSpace::Personal,
        title: None,
        text: Some("Wi-Fi: kiesel".into()),
        created: 1_700_000_000_000,
        deleted: false,
        version: 4,
    };
    let wire = serde_json::to_value(&note).unwrap();
    assert_eq!(
        wire,
        json!({"id": 2, "space": {"kind": "personal"}, "text": "Wi-Fi: kiesel",
               "created": 1_700_000_000_000u64, "version": 4})
    );
    assert_eq!(serde_json::from_value::<Note>(wire).unwrap(), note);
    let key = "8d0c8f0e-6a58-4f4c-a0a6-0a1b2c3d4e5f";
    let create: CreateNote = serde_json::from_value(
        json!({"key": key, "space": {"kind": "personal"}, "created": 5, "title": "x"}),
    )
    .unwrap();
    assert_eq!(create.text, None);
}

#[test]
fn calendar_shapes() {
    use app::protocol::UserId;
    use app::protocol::calendar::{CalendarEntry, EntrySpace};
    let entry = CalendarEntry {
        id: 1,
        space: EntrySpace::Personal,
        owner: UserId(4),
        title: "Dentist".into(),
        color: "money".into(),
        day: "2026-12-24".into(),
        deleted: false,
        version: 2,
    };
    // A live entry carries no `deleted`; an older peer's entry reads as live.
    let wire = serde_json::to_value(&entry).unwrap();
    assert!(wire.get("deleted").is_none());
    assert_eq!(
        serde_json::from_value::<CalendarEntry>(wire).unwrap(),
        entry
    );
    let gone = CalendarEntry {
        deleted: true,
        ..entry
    };
    let wire = serde_json::to_value(&gone).unwrap();
    assert_eq!(wire["deleted"], json!(true));
    assert_eq!(serde_json::from_value::<CalendarEntry>(wire).unwrap(), gone);
}

#[test]
fn wish_shapes() {
    use app::protocol::task::TaskSpace;
    use app::protocol::wishlist::{Wish, WishFields, WishProblem, is_web_link, matches};
    let wish = Wish {
        id: 4,
        space: TaskSpace::Household(2),
        fields: WishFields {
            title: "Scarf".into(),
            note: None,
            link: Some("https://example.org/scarf".into()),
            got: false,
            person: Some(9),
        },
        deleted: false,
        version: 7,
    };
    let wire = serde_json::to_value(&wish).unwrap();
    assert_eq!(
        wire,
        json!({"id": 4, "space": {"kind": "household", "id": 2}, "title": "Scarf",
               "link": "https://example.org/scarf", "got": false, "person": 9,
               "deleted": false, "version": 7})
    );
    assert_eq!(serde_json::from_value::<Wish>(wire).unwrap(), wish);
    assert!(matches(&wish.fields, "scarf EXAMPLE"));
    assert!(!matches(&wish.fields, "hat"));
    assert!(is_web_link("http://a.b") && is_web_link("HTTPS://a.b/c"));
    assert!(!is_web_link("ftp://a.b") && !is_web_link("https://") && !is_web_link("https://a b"));
    let mut bad = WishFields {
        title: "x".into(),
        link: Some("mailto:a@b.c".into()),
        ..WishFields::default()
    };
    assert_eq!(bad.tidy(), Err(WishProblem::Link));
    assert_eq!(
        serde_json::to_value(ErrorCode::InvalidLink).unwrap(),
        json!("invalid_link")
    );
}

#[test]
fn document_shapes() {
    use app::protocol::document::{Document, download_name, tidy_name, type_allowed};
    use app::protocol::task::TaskSpace;
    let document = Document {
        id: 2,
        space: TaskSpace::Personal,
        folder: None,
        name: "Lease".into(),
        content_type: "application/pdf".into(),
        size: 10,
        created_ms: 5,
        can_change: true,
    };
    let wire = serde_json::to_value(&document).unwrap();
    assert_eq!(
        wire,
        json!({"id": 2, "space": {"kind": "personal"}, "name": "Lease",
               "content_type": "application/pdf", "size": 10, "created_ms": 5, "can_change": true})
    );
    assert_eq!(serde_json::from_value::<Document>(wire).unwrap(), document);
    let allowed = vec!["application/pdf".to_owned(), "image/*".to_owned()];
    assert!(type_allowed("Application/PDF; charset=x", &allowed));
    assert!(type_allowed("image/webp", &allowed));
    assert!(!type_allowed("image/", &allowed));
    assert!(!type_allowed("text/html", &allowed));
    assert!(!type_allowed("", &allowed));
    assert_eq!(tidy_name("  a b "), Some("a b".into()));
    assert_eq!(tidy_name("  "), None);
    assert_eq!(tidy_name("a\nb"), None);
    assert_eq!(download_name("../../x\"y"), ".._.._x_y");
    assert_eq!(
        serde_json::to_value(ErrorCode::FileTooLarge).unwrap(),
        json!("file_too_large")
    );
}

#[test]
fn recipe_shapes() {
    use app::protocol::recipe::{RecipeFields, RecipeProblem, all_tags};
    let mut fields: RecipeFields = serde_json::from_value(json!({
        "title": " Soup ",
        "ingredient_groups": [{"ingredients": [{"name": "Water", "amount": 1.5, "unit": "l"}]}],
        "step_groups": [{"name": "All", "steps": ["Boil"]}],
        "tags": ["soup", "vegan"],
        "nutrition": {"calories": 120}
    }))
    .unwrap();
    assert_eq!(fields.tidy(), Ok(()));
    assert_eq!(fields.title, "Soup");
    let wire = serde_json::to_value(&fields).unwrap();
    assert_eq!(
        wire["ingredient_groups"][0]["ingredients"][0],
        json!({"name": "Water", "amount": 1.5, "unit": "l"})
    );
    assert!(wire.get("servings").is_none());
    assert_eq!(
        serde_json::from_value::<RecipeFields>(wire).unwrap(),
        fields
    );
    // Every tag is in one group only, so a tag names its group.
    let tags: Vec<_> = all_tags().map(|(_, tag)| tag).collect();
    let mut unique = tags.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(tags.len(), unique.len());
    fields.nutrition.as_mut().unwrap().fat = Some(-1.0);
    assert_eq!(fields.tidy(), Err(RecipeProblem::Nutrition));
    assert_eq!(
        serde_json::to_value(ErrorCode::InvalidUnit).unwrap(),
        json!("invalid_unit")
    );
}

#[test]
fn shopping_shapes() {
    use app::protocol::shopping::{
        AddRecipe, ItemFields, ShoppingItem, ShoppingList, ShoppingProblem, shopping_recipe_path,
    };
    let item: ShoppingItem = serde_json::from_value(json!({
        "id": 3, "space": {"kind": "personal"}, "list": 2, "name": "Flour",
        "amount": 200.0, "unit": "g", "ticked": false, "version": 9
    }))
    .unwrap();
    assert_eq!(item.fields.list, 2);
    let wire = serde_json::to_value(&item).unwrap();
    assert_eq!(wire["unit"], "g");
    assert_eq!(wire["list"], 2);
    let list: ShoppingList = serde_json::from_value(
        json!({"id": 1, "space": {"kind": "household", "id": 4}, "name": "Weekly", "version": 2}),
    )
    .unwrap();
    assert!(!list.can_delete && !list.deleted);
    assert_eq!(
        serde_json::to_value(AddRecipe {
            recipe: 5,
            servings: None,
            language: None,
        })
        .unwrap(),
        json!({"recipe": 5})
    );
    assert_eq!(shopping_recipe_path(7), "/api/shopping-lists/7/recipe");

    let line = |name: &str, amount, unit: Option<&str>, ticked| ItemFields {
        list: 1,
        name: name.into(),
        amount,
        unit: unit.map(str::to_owned),
        ticked,
        shop: None,
    };
    // Name and unit match (case and spaces ignored), nothing ticked, amounts both or neither.
    let flour = line("Flour", Some(200.0), Some("g"), false);
    assert!(flour.merges_with(&line(" flour ", Some(100.0), Some("g"), false)));
    assert!(!flour.merges_with(&line("Flour", Some(1.0), Some("cup"), false)));
    assert!(!flour.merges_with(&line("Flour", Some(1.0), Some("g"), true)));
    assert!(!flour.merges_with(&line("Flour", None, None, false)));
    assert!(line("Salt", None, None, false).merges_with(&line("salt", None, None, false)));
    // A line moved to a shop is never merged into, and a moved item does not merge.
    let moved = ItemFields {
        shop: Some("aldi".into()),
        ..flour.clone()
    };
    assert!(!moved.merges_with(&flour) && !flour.merges_with(&moved));
    let mut sum = flour.clone();
    sum.absorb(&line("flour", Some(100.0), Some("g"), false));
    assert_eq!(sum.amount, Some(300.0));

    for shop in ["Aldi", "a b", "x/y", &"a".repeat(41)] {
        let mut bad = ItemFields {
            shop: Some(shop.into()),
            ..line("X", None, None, false)
        };
        assert_eq!(bad.tidy(), Err(ShoppingProblem::Shop), "{shop}");
    }
    let mut ok = ItemFields {
        shop: Some(" rewe-city ".into()),
        ..line("X", None, None, false)
    };
    assert_eq!(ok.tidy(), Ok(()));
    assert_eq!(ok.shop.as_deref(), Some("rewe-city"));
    let mut bad = line("X", Some(1.0), Some("bucket"), false);
    assert_eq!(bad.tidy(), Err(ShoppingProblem::Unit));
    let mut bad = line("X", None, Some("g"), false);
    assert_eq!(bad.tidy(), Err(ShoppingProblem::Unit));
    let mut bad = line("X", Some(0.0), None, false);
    assert_eq!(bad.tidy(), Err(ShoppingProblem::Amount));
}

#[test]
fn pantry_shapes() {
    use app::protocol::pantry::{AddStaple, PantryQuery, default_staples, staple_key, tidy_staple};
    let add: AddStaple = serde_json::from_value(
        json!({"space": {"kind": "household", "id": 3}, "name": "Salt", "language": "de"}),
    )
    .unwrap();
    assert_eq!(add.language.as_deref(), Some("de"));
    let query: PantryQuery = serde_json::from_value(json!({"household": 3})).unwrap();
    assert_eq!(
        serde_json::to_value(query.space()).unwrap(),
        json!({"kind": "household", "id": 3})
    );
    assert_eq!(staple_key("  Sea   SALT "), "sea salt");
    assert_ne!(staple_key("salt"), staple_key("sea salt"));
    assert_eq!(tidy_staple("  a   b ").unwrap(), "a b");
    assert!(tidy_staple("  ").is_err());
    for language in ["en", "de", "es", "fr", "it"] {
        assert!(default_staples(Some(language)).len() >= 5);
    }
    assert_eq!(default_staples(Some("xx")), default_staples(None));
}

#[test]
fn meal_shapes() {
    use app::protocol::meal::{MealFields, MealProblem, check_range, is_day};
    let fields: MealFields = serde_json::from_value(json!({
        "plan": 1, "day": "2026-12-07", "slot": "midday", "recipe": 4, "servings": 2
    }))
    .unwrap();
    assert_eq!(fields.tidy(), Ok(()));
    assert_eq!(serde_json::to_value(&fields).unwrap()["slot"], "midday");
    for (day, slot, servings, problem) in [
        ("2026-02-30", "midday", 2, MealProblem::Day),
        ("+2026-12-07", "midday", 2, MealProblem::Day),
        ("2026-12-07", "snack", 2, MealProblem::Slot),
        ("2026-12-07", "midday", 0, MealProblem::Servings),
    ] {
        let bad = MealFields {
            day: day.into(),
            slot: slot.into(),
            servings,
            ..fields.clone()
        };
        assert_eq!(bad.tidy(), Err(problem), "{day} {slot}");
    }
    // Leftovers name their cooking meal; a normal meal leaves the field out.
    assert!(
        serde_json::to_value(&fields)
            .unwrap()
            .get("leftover_of")
            .is_none()
    );
    let left: MealFields = serde_json::from_value(json!({
        "plan": 1, "day": "2026-12-08", "slot": "midday", "recipe": 4, "servings": 1,
        "leftover_of": 9
    }))
    .unwrap();
    assert_eq!(left.leftover_of, Some(9));
    assert_eq!(serde_json::to_value(&left).unwrap()["leftover_of"], 9);
    assert!(is_day("2028-02-29") && !is_day("2027-02-29"));
    assert_eq!(check_range("2026-12-07", "2026-12-07"), Ok(()));
    assert_eq!(
        check_range("2026-12-08", "2026-12-07"),
        Err(MealProblem::Range)
    );
    assert_eq!(
        check_range("2026-01-01", "2027-12-31"),
        Err(MealProblem::Range)
    );
    assert_eq!(check_range("x", "2026-12-07"), Err(MealProblem::Day));
}

#[test]
fn money_shapes() {
    use app::protocol::money::{ExpenseFields, MoneyProblem, tidy_category_name};
    let mut fields: ExpenseFields = serde_json::from_value(json!({
        "amount": 1250, "day": "2026-12-07", "category": 3, "note": "  bread "
    }))
    .unwrap();
    assert_eq!(fields.tidy(), Ok(()));
    assert_eq!(fields.note, "bread");
    // No category and no note are left out or empty.
    let bare: ExpenseFields =
        serde_json::from_value(json!({ "amount": 1, "day": "2026-12-07" })).unwrap();
    assert_eq!(bare.category, None);
    assert!(
        serde_json::to_value(&bare)
            .unwrap()
            .get("category")
            .is_none()
    );
    for (amount, day, problem) in [
        (0, "2026-12-07", MoneyProblem::Amount),
        (-1, "2026-12-07", MoneyProblem::Amount),
        (100_000_000_001, "2026-12-07", MoneyProblem::Amount),
        (1, "2026-02-30", MoneyProblem::Day),
    ] {
        let mut bad = ExpenseFields {
            amount,
            day: day.into(),
            ..fields.clone()
        };
        assert_eq!(bad.tidy(), Err(problem), "{amount} {day}");
    }
    let mut name = "  Eating   out ".to_owned();
    assert_eq!(tidy_category_name(&mut name), Ok(()));
    assert_eq!(name, "Eating out");
    assert_eq!(
        tidy_category_name(&mut String::from(" ")),
        Err(MoneyProblem::Name)
    );
}

#[test]
fn split_shapes() {
    use app::protocol::money::{ExpenseFields, MoneyProblem, Share, Split};
    let fields: ExpenseFields = serde_json::from_value(json!({
        "amount": 3001, "day": "2026-12-09", "payer": 4,
        "split": { "kind": "percent", "shares": [{ "user": 4, "bp": 3333 }, { "user": 5, "bp": 6667 }] }
    }))
    .unwrap();
    assert_eq!(fields.payer, Some(4));
    assert_eq!(
        fields.split,
        Some(Split::Percent {
            shares: vec![Share { user: 4, bp: 3333 }, Share { user: 5, bp: 6667 }]
        })
    );
    assert_eq!(fields.clone().tidy(), Ok(()));
    for kind in ["equal", "alone", "others"] {
        let split: Split = serde_json::from_value(json!({ "kind": kind })).unwrap();
        assert_eq!(
            serde_json::to_value(&split).unwrap(),
            json!({ "kind": kind })
        );
    }
    let mut short = fields;
    short.split = Some(Split::Percent {
        shares: vec![Share { user: 4, bp: 9999 }],
    });
    assert_eq!(short.tidy(), Err(MoneyProblem::Split));
    // Without payer and split, neither is written.
    let bare: ExpenseFields =
        serde_json::from_value(json!({ "amount": 1, "day": "2026-12-09" })).unwrap();
    let written = serde_json::to_value(&bare).unwrap();
    assert!(written.get("payer").is_none() && written.get("split").is_none());
}

#[test]
fn budget_shapes() {
    use app::protocol::money::{BudgetFields, MoneyProblem};
    let fields: BudgetFields =
        serde_json::from_value(json!({ "category": 3, "amount": 5000 })).unwrap();
    assert_eq!(fields.tidy(), Ok(()));
    // The budget of everything has no category.
    let total: BudgetFields = serde_json::from_value(json!({ "amount": 80000 })).unwrap();
    assert_eq!(total.category, None);
    assert!(
        serde_json::to_value(&total)
            .unwrap()
            .get("category")
            .is_none()
    );
    for amount in [0, -1, 100_000_000_001] {
        assert_eq!(
            BudgetFields {
                category: None,
                amount
            }
            .tidy(),
            Err(MoneyProblem::Amount)
        );
    }
}

#[test]
fn bill_and_saving_shapes() {
    use app::protocol::money::{
        BillFields, MoneyProblem, Repeat, SavingEntryFields, SavingGoalFields, next_due,
    };
    let mut bill: BillFields = serde_json::from_value(json!({
        "name": " Rent ", "amount": 80000, "due": "2026-01-31", "repeat": "monthly"
    }))
    .unwrap();
    assert_eq!(bill.tidy(), Ok(()));
    assert_eq!(bill.name, "Rent");
    assert_eq!(bill.repeat, Repeat::Monthly);
    let once: BillFields =
        serde_json::from_value(json!({ "name": "x", "amount": 1, "due": "2026-01-31" })).unwrap();
    assert_eq!(once.repeat, Repeat::Once);
    // The end of the month stays the end of the month.
    assert_eq!(
        next_due("2026-01-31", 31, Repeat::Monthly).as_deref(),
        Some("2026-02-28")
    );
    assert_eq!(
        next_due("2026-02-28", 31, Repeat::Monthly).as_deref(),
        Some("2026-03-31")
    );
    assert_eq!(
        next_due("2028-01-31", 31, Repeat::Monthly).as_deref(),
        Some("2028-02-29")
    );
    assert_eq!(
        next_due("2026-11-30", 30, Repeat::Quarterly).as_deref(),
        Some("2027-02-28")
    );
    assert_eq!(
        next_due("2028-02-29", 29, Repeat::Yearly).as_deref(),
        Some("2029-02-28")
    );
    assert_eq!(
        next_due("2029-02-28", 29, Repeat::Yearly).as_deref(),
        Some("2030-02-28")
    );
    assert_eq!(
        next_due("2026-12-31", 31, Repeat::Monthly).as_deref(),
        Some("2027-01-31")
    );
    assert_eq!(
        next_due("2026-12-28", 28, Repeat::Weekly).as_deref(),
        Some("2027-01-04")
    );
    assert_eq!(next_due("2026-12-28", 28, Repeat::Once), None);
    let mut zero = bill.clone();
    zero.amount = 0;
    assert_eq!(zero.tidy(), Err(MoneyProblem::Amount));
    let mut goal = SavingGoalFields {
        name: "Holiday".into(),
        target: 1,
        date: Some("2027-02-30".into()),
    };
    assert_eq!(goal.tidy(), Err(MoneyProblem::Day));
    goal.date = None;
    assert_eq!(goal.tidy(), Ok(()));
    let mut entry = SavingEntryFields {
        goal: 1,
        amount: -5,
        day: "2026-12-01".into(),
        note: " x ".into(),
    };
    assert_eq!(entry.tidy(), Ok(()));
    assert_eq!(entry.note, "x");
    entry.amount = 0;
    assert_eq!(entry.tidy(), Err(MoneyProblem::Amount));
}

#[test]
fn receipt_shapes() {
    use app::protocol::money::{MoneyProblem, ReceiptFields};
    let mut fields: ReceiptFields = serde_json::from_value(json!({
        "shop": " Corner  shop ", "day": "2026-12-10", "total": 550,
        "items": [
            { "name": "Milk", "amount": 250, "category": 3 },
            { "name": "Soap", "amount": 400 },
            { "name": "Coupon", "amount": -100 }
        ]
    }))
    .unwrap();
    assert_eq!(fields.tidy(), Ok(()));
    assert_eq!(fields.shop, "Corner shop");
    assert_eq!(fields.item_sum(), 550);
    assert!(!fields.converted && fields.photo.is_none());
    assert!(
        serde_json::to_value(&fields).unwrap()["items"][1]
            .get("category")
            .is_none()
    );
    let mut off = fields.clone();
    off.converted = true;
    off.total = 551;
    assert_eq!(off.tidy(), Err(MoneyProblem::Receipt));
    let mut none: ReceiptFields = serde_json::from_value(
        json!({ "shop": "x", "day": "2026-12-10", "total": 5, "converted": true }),
    )
    .unwrap();
    assert_eq!(none.tidy(), Ok(()));
    let mut zero = fields.clone();
    zero.items[0].amount = 0;
    assert_eq!(zero.tidy(), Err(MoneyProblem::Amount));
}

#[test]
fn quest_shapes() {
    use app::protocol::quest::{
        COMPANION_PATH, Creature, Element, OpenedChest, QUESTS_PATH, Quest, QuestKind, Rarity,
        SetCompanionRequest, Stats, open_chest_path,
    };
    assert_eq!(COMPANION_PATH, "/api/companion");
    assert_eq!(
        serde_json::to_value(Element::Plant).unwrap(),
        json!("plant")
    );
    assert_eq!(Element::Fire.as_str(), "fire");
    assert_eq!(
        serde_json::to_value(SetCompanionRequest { species: None }).unwrap(),
        json!({"species": null})
    );
    assert_eq!(
        serde_json::to_value(Stats {
            health: 1,
            attack: 2,
            defense: 3,
            speed: 4
        })
        .unwrap(),
        json!({"health": 1, "attack": 2, "defense": 3, "speed": 4})
    );
    assert_eq!(QUESTS_PATH, "/api/quests");
    assert_eq!(open_chest_path(7), "/api/chests/7/open");
    assert_eq!(
        serde_json::to_value(Rarity::Legendary).unwrap(),
        json!("legendary")
    );
    assert_eq!(
        serde_json::to_value(QuestKind::TaskDone).unwrap(),
        json!("task_done")
    );
    assert_eq!(QuestKind::TaskDone.as_str(), "task_done");
    for (kind, text) in [
        (QuestKind::MealCooked, "meal_cooked"),
        (QuestKind::ShoppingTicked, "shopping_ticked"),
        (QuestKind::RoutineDone, "routine_done"),
        (QuestKind::AnyActivity, "any_activity"),
        (QuestKind::DailiesCleared, "dailies_cleared"),
    ] {
        assert_eq!(serde_json::to_value(kind).unwrap(), json!(text));
        assert_eq!(kind.as_str(), text);
    }
    assert_eq!(
        app::protocol::recipe::recipe_cooked_path(4),
        "/api/recipes/4/cooked"
    );
    let quest = Quest {
        id: 1,
        key: "tasks_1".into(),
        kind: "task_done".into(),
        goal: 1,
        progress: 0,
        chest: "wooden".into(),
        chest_id: None,
    };
    assert_eq!(
        serde_json::to_value(&quest).unwrap(),
        json!({"id": 1, "key": "tasks_1", "kind": "task_done", "goal": 1,
               "progress": 0, "chest": "wooden", "chest_id": null})
    );
    // Weekly quests are additive: an answer without them still reads.
    let older: app::protocol::quest::QuestsResponse =
        serde_json::from_value(json!({"day": "2026-12-16", "quests": []})).unwrap();
    assert!(older.weekly.is_empty() && older.week_ends.is_empty());
    let newer = app::protocol::quest::QuestsResponse {
        day: "2026-12-16".into(),
        quests: vec![],
        weekly: vec![quest.clone()],
        week_ends: "2026-12-20".into(),
    };
    let value = serde_json::to_value(&newer).unwrap();
    assert_eq!(value["week_ends"], json!("2026-12-20"));
    assert_eq!(value["weekly"][0]["key"], json!("tasks_1"));
    // A newer server may add fields; an older client ignores them.
    let opened: OpenedChest = serde_json::from_value(json!({
        "chest": 3, "chest_key": "wooden", "kind": "creature", "species": "mossling", "rarity": "common",
        "element": "water", "season": null, "is_new": false, "count": 2, "experience_gained": 10, "level": 2,
        "leveled_up": true, "experience": 5, "next_level_experience": 25,
        "item": null, "slot": null, "from_the_future": 1
    }))
    .unwrap();
    assert_eq!((opened.rarity, opened.is_new), (Rarity::Common, false));
    assert_eq!(opened.element, "water");
    assert_eq!((opened.experience_gained, opened.level), (10, 2));
    assert!(opened.leveled_up);
    let creature: Creature = serde_json::from_value(json!({
        "species": "x", "rarity": "epic", "element": "fire", "count": 0, "season": "winter",
        "first_at_ms": null, "level": 1, "experience": 0, "next_level_experience": 20,
        "stats": {"health": 1, "attack": 2, "defense": 3, "speed": 4},
        "bonus": {"health": 0, "attack": 0, "defense": 0, "speed": 0}, "companion": false
    }))
    .unwrap();
    assert_eq!(creature.season.as_deref(), Some("winter"));
    assert_eq!(
        (creature.element.as_str(), creature.stats.speed),
        ("fire", 4)
    );
    assert_eq!(creature.next_level_experience, Some(20));
}

#[test]
fn secret_shapes() {
    use app::protocol::secret::{SecretChange, SecretState, SecretStatus, SecretsResponse};
    assert_eq!(
        serde_json::to_value(SecretChange::Replace { value: "v".into() }).unwrap(),
        json!({"action": "replace", "value": "v"})
    );
    assert_eq!(
        serde_json::to_value(SecretChange::Clear).unwrap(),
        json!({"action": "clear"})
    );
    // The answer has a status and no value field to put one in.
    assert_eq!(
        serde_json::to_value(SecretsResponse {
            key_configured: false,
            secrets: vec![SecretState {
                name: "a".into(),
                status: SecretStatus::Unreadable
            }]
        })
        .unwrap(),
        json!({"key_configured": false, "secrets": [{"name": "a", "status": "unreadable"}]})
    );
    assert_eq!(
        serde_json::to_value(SecretStatus::NotSet).unwrap(),
        json!("not_set")
    );
}

#[test]
fn ai_settings_shapes() {
    use app::protocol::ai::{AiJob, AiJobSettings, AiProvider};
    assert_eq!(
        serde_json::to_value(AiJobSettings::default()).unwrap(),
        json!({"provider": "none"})
    );
    // Values left out mean the provider's default; unknown fields are ignored.
    let settings: AiJobSettings =
        serde_json::from_value(json!({"provider": "openrouter", "from_the_future": 1})).unwrap();
    assert_eq!(settings.provider, AiProvider::Openrouter);
    assert_eq!(settings.base_url, None);
    let custom: AiJobSettings = serde_json::from_value(
        json!({"provider": "custom", "base_url": "http://x/v1", "model": "m"}),
    )
    .unwrap();
    assert_eq!(custom.model.as_deref(), Some("m"));
    for (job, name, secret) in [
        (AiJob::Parsing, "parsing", "ai_key_parsing"),
        (AiJob::Vision, "vision", "ai_key_vision"),
        (
            AiJob::Transcription,
            "transcription",
            "ai_key_transcription",
        ),
    ] {
        assert_eq!(serde_json::to_value(job).unwrap(), json!(name));
        assert_eq!(job.secret_name(), secret);
        assert!(app::protocol::secret::ADMIN_SECRET_NAMES.contains(&secret));
    }
}

#[test]
fn import_shapes() {
    use app::protocol::import::{
        CreateImport, ImportDraft, ImportFailure, ImportJob, ImportKind, ImportStatus, ImportStep,
    };
    use app::protocol::recipe::{Nutrition, RecipeFields};
    assert_eq!(
        serde_json::to_value(CreateImport::RecipeUrl {
            url: "https://a.b/r".into(),
            language: None
        })
        .unwrap(),
        json!({"kind": "recipe_url", "url": "https://a.b/r"})
    );
    let job = ImportJob {
        id: 7,
        kind: ImportKind::RecipeUrl,
        status: ImportStatus::Done,
        step: ImportStep::Done,
        failure: None,
        draft: Some(ImportDraft {
            recipe: RecipeFields {
                title: "Soup".into(),
                nutrition: Some(Nutrition {
                    calories: Some(90.0),
                    estimated: true,
                    ..Nutrition::default()
                }),
                ..RecipeFields::default()
            },
            ai_used: true,
        }),
    };
    let value = serde_json::to_value(&job).unwrap();
    assert_eq!(
        value["draft"]["recipe"]["nutrition"],
        json!({"calories": 90.0, "estimated": true})
    );
    assert_eq!(serde_json::from_value::<ImportJob>(value).unwrap(), job);
    // Nutrition that is not estimated does not carry the flag, and old data without it decodes.
    let plain = serde_json::to_value(Nutrition {
        calories: Some(1.0),
        ..Nutrition::default()
    })
    .unwrap();
    assert_eq!(plain, json!({"calories": 1.0}));
    assert!(
        !serde_json::from_value::<Nutrition>(plain)
            .unwrap()
            .estimated
    );
    assert_eq!(
        serde_json::to_value(ImportFailure::AddressNotAllowed).unwrap(),
        json!("address_not_allowed")
    );
    assert_eq!(
        serde_json::to_value(ImportStep::AskingAi).unwrap(),
        json!("asking_ai")
    );
    // Pasted text (#27) and the new kinds and failures.
    assert_eq!(
        serde_json::to_value(CreateImport::RecipeText {
            text: "Soup".into(),
            language: None
        })
        .unwrap(),
        json!({"kind": "recipe_text", "text": "Soup"})
    );
    assert_eq!(
        serde_json::to_value(ImportKind::RecipePhoto).unwrap(),
        json!("recipe_photo")
    );
    assert_eq!(
        serde_json::to_value(ImportFailure::ImagesNotSupported).unwrap(),
        json!("images_not_supported")
    );
    assert_eq!(
        serde_json::to_value(ImportFailure::NothingReadable).unwrap(),
        json!("nothing_readable")
    );
    assert_eq!(
        serde_json::to_value(app::protocol::error::ErrorCode::ImportTextTooLong).unwrap(),
        json!("import_text_too_long")
    );
    // Reading a receipt photo (#35).
    assert_eq!(
        serde_json::to_value(app::protocol::money::ReceiptRead::Check).unwrap(),
        json!("check")
    );
    assert_eq!(
        serde_json::to_value(app::protocol::money::ReceiptFields {
            read: Some(app::protocol::money::ReceiptRead::Reading),
            ..Default::default()
        })
        .unwrap()["read"],
        json!("reading")
    );
    assert!(
        serde_json::to_value(app::protocol::money::ReceiptFields::default())
            .unwrap()
            .get("read")
            .is_none()
    );
    assert_eq!(
        serde_json::to_value(ImportKind::ReceiptPhoto).unwrap(),
        json!("receipt_photo")
    );
    // Adding the missing part of a recipe (#29).
    assert_eq!(
        serde_json::to_value(app::protocol::recipe::CompleteRecipe {
            recipe: serde_json::from_value(
                json!({"title": "Pizza", "ingredient_groups": [], "step_groups": [], "tags": []})
            )
            .unwrap(),
            message: "the dough".into(),
            language: None,
        })
        .unwrap()["message"],
        json!("the dough")
    );
    assert_eq!(
        serde_json::to_value(app::protocol::recipe::RecipeAddition::default()).unwrap(),
        json!({"ingredient_groups": [], "step_groups": []})
    );
    assert_eq!(
        serde_json::to_value(app::protocol::error::ErrorCode::AiNotSetUp).unwrap(),
        json!("ai_not_set_up")
    );
    assert_eq!(
        serde_json::to_value(app::protocol::error::ErrorCode::AiFailed).unwrap(),
        json!("ai_failed")
    );
    // Short videos (#28).
    assert_eq!(
        serde_json::to_value(CreateImport::RecipeVideo {
            url: "https://youtu.be/a".into(),
            language: Some("de".into())
        })
        .unwrap(),
        json!({"kind": "recipe_video", "url": "https://youtu.be/a", "language": "de"})
    );
    assert_eq!(
        serde_json::to_value(ImportKind::RecipeVideo).unwrap(),
        json!("recipe_video")
    );
    assert_eq!(
        serde_json::to_value(ImportStep::Transcribing).unwrap(),
        json!("transcribing")
    );
    for (failure, name) in [
        (ImportFailure::UnsupportedVideo, "unsupported_video"),
        (ImportFailure::VideoUnavailable, "video_unavailable"),
        (ImportFailure::VideoTooLong, "video_too_long"),
        (ImportFailure::VideoFailed, "video_failed"),
        (ImportFailure::VideoToolsMissing, "video_tools_missing"),
    ] {
        assert_eq!(serde_json::to_value(failure).unwrap(), json!(name));
    }
    assert_eq!(
        serde_json::to_value(app::protocol::error::ErrorCode::UnsupportedVideo).unwrap(),
        json!("unsupported_video")
    );
}

#[test]
fn avatar_shapes() {
    use app::protocol::avatar::{
        AVATAR_LOOK_PATH, AVATAR_PATH, AVATAR_WORN_PATH, AvatarLook, AvatarResponse,
        SetWornRequest, Slot, WardrobeItem, Worn,
    };
    use app::protocol::quest::{Chest, DropKind, OpenedChest, Rarity};
    assert_eq!(AVATAR_PATH, "/api/avatar");
    assert_eq!(AVATAR_LOOK_PATH, "/api/avatar/look");
    assert_eq!(AVATAR_WORN_PATH, "/api/avatar/worn");
    assert_eq!(serde_json::to_value(Slot::Top).unwrap(), json!("top"));
    assert_eq!(Slot::parse("shoes"), Some(Slot::Shoes));
    // Faces are never worn or chosen, so there is no slot for them.
    assert_eq!(Slot::parse("face"), None);
    assert_eq!(Slot::parse("outfit"), None);
    assert!(
        serde_json::from_value::<SetWornRequest>(json!({"slot": "face", "item": "face_friendly"}))
            .is_err()
    );
    assert_eq!(
        serde_json::to_value(DropKind::Clothing).unwrap(),
        json!("clothing")
    );
    assert_eq!(DropKind::Creature.as_str(), "creature");
    let look = AvatarLook {
        skin: "#F4C7A4".into(),
        hair_color: "#7A4E32".into(),
        underwear_color: "#F2F2EE".into(),
    };
    assert_eq!(
        serde_json::to_value(&look).unwrap(),
        json!({"skin": "#F4C7A4", "hair_color": "#7A4E32", "underwear_color": "#F2F2EE"})
    );
    // An older client does not know the underwear colour: it reads as none.
    let older: AvatarLook =
        serde_json::from_value(json!({"skin": "#F4C7A4", "hair_color": "#7A4E32"})).unwrap();
    assert_eq!(older.underwear_color, "");
    assert_eq!(
        serde_json::to_value(SetWornRequest {
            slot: Slot::Shoes,
            item: None
        })
        .unwrap(),
        json!({"slot": "shoes", "item": null})
    );
    // A newer server may add fields; an older client ignores them.
    let answer: AvatarResponse = serde_json::from_value(json!({
        "look": {"skin": "#F4C7A4", "hair_color": "#7A4E32", "underwear_color": "#F2F2EE", "x": 1},
        "options": {"skin": ["#F4C7A4"], "hair_color": ["#7A4E32"], "underwear_color": ["#F2F2EE"]},
        "worn": [{"slot": "top", "item": "top_plain_tshirt"}],
        "items": [{"key": "top_hoodie_red", "slot": "top", "rarity": "rare", "season": null,
                   "default_unlocked": false, "owned": true, "first_at_ms": 5}],
        "from_the_future": true
    }))
    .unwrap();
    assert_eq!(answer.look, look);
    assert_eq!(
        answer.worn,
        [Worn {
            slot: Slot::Top,
            item: "top_plain_tshirt".into()
        }]
    );
    assert_eq!(
        answer.items,
        [WardrobeItem {
            key: "top_hoodie_red".into(),
            slot: Slot::Top,
            rarity: Rarity::Rare,
            season: None,
            default_unlocked: false,
            owned: true,
            first_at_ms: Some(5)
        }]
    );
    let chest: Chest = serde_json::from_value(json!({
        "id": 1, "key": "clothing", "earned_at_ms": 2, "season": null, "drops": "clothing"
    }))
    .unwrap();
    assert_eq!(chest.drops, "clothing");
    let opened: OpenedChest = serde_json::from_value(json!({
        "chest": 1, "chest_key": "clothing", "kind": "clothing", "species": "",
        "rarity": "rare", "element": "", "season": null, "is_new": true, "count": 1,
        "experience_gained": 0, "level": 1, "leveled_up": false, "experience": 0,
        "next_level_experience": 20, "item": "top_hoodie_red", "slot": "top"
    }))
    .unwrap();
    assert_eq!(
        (opened.item.as_deref(), opened.slot.as_deref()),
        (Some("top_hoodie_red"), Some("top"))
    );
}

#[test]
fn boost_shapes() {
    use app::protocol::boost::{
        BOOST_PREVIEW_PATH, BOOST_USE_PATH, BOOSTS_PATH, Blocked, BoostResult, BoostsResponse,
        MAX_REQUEST_ID, UseBoostRequest,
    };
    use app::protocol::quest::{BoostKind, DropKind, StatKey, Stats};
    assert_eq!(BOOSTS_PATH, "/api/boosts");
    assert_eq!(BOOST_PREVIEW_PATH, "/api/boosts/preview");
    assert_eq!(BOOST_USE_PATH, "/api/boosts/use");
    assert_eq!(MAX_REQUEST_ID, 64);
    assert_eq!(
        serde_json::to_value(DropKind::Boost).unwrap(),
        json!("boost")
    );
    assert_eq!(
        serde_json::to_value(BoostKind::Booster).unwrap(),
        json!("booster")
    );
    assert_eq!(BoostKind::Potion.as_str(), "potion");
    assert_eq!(
        serde_json::to_value(StatKey::Defense).unwrap(),
        json!("defense")
    );
    assert_eq!(
        serde_json::to_value(Blocked::StatCap).unwrap(),
        json!("stat_cap")
    );
    assert_eq!(Blocked::MaxLevel.as_str(), "max_level");
    let stats = Stats {
        health: 1,
        attack: 2,
        defense: 3,
        speed: 4,
    };
    assert_eq!(stats.get(StatKey::Speed), 4);
    assert_eq!(stats.with(StatKey::Health, 9).health, 9);
    assert_eq!(stats.plus(stats).total(), 20);
    assert_eq!(
        serde_json::to_value(UseBoostRequest {
            item: "xp_potion".into(),
            species: "kettlefox".into(),
            request_id: "r1".into()
        })
        .unwrap(),
        json!({"item": "xp_potion", "species": "kettlefox", "request_id": "r1"})
    );
    // A newer server may add fields; an older client ignores them.
    let answer: BoostsResponse = serde_json::from_value(json!({
        "items": [{"key": "health_tonic", "kind": "booster", "rarity": "rare", "season": null,
                   "count": 2, "value": 2, "stat": "health", "from_the_future": 1}],
        "stat_bonus_cap": 10
    }))
    .unwrap();
    assert_eq!((answer.items[0].count, answer.stat_bonus_cap), (2, 10));
    assert_eq!(answer.items[0].stat.as_deref(), Some("health"));
    let result: BoostResult = serde_json::from_value(json!({
        "item": "xp_potion", "species": "kettlefox", "used": true, "blocked": null,
        "experience_gained": 60, "level_before": 1, "level": 3, "leveled_up": true,
        "stat": null, "stat_gained": 0, "count": 1,
        "creature": {"species": "kettlefox", "rarity": "rare", "element": "fire", "count": 1,
                     "season": null, "first_at_ms": 1, "level": 3, "experience": 15,
                     "next_level_experience": 30,
                     "stats": {"health": 20, "attack": 22, "defense": 12, "speed": 20},
                     "bonus": {"health": 0, "attack": 0, "defense": 0, "speed": 0},
                     "companion": false}
    }))
    .unwrap();
    assert_eq!(
        (result.level, result.creature.level, result.blocked),
        (3, 3, None)
    );
}

#[test]
fn battle_shapes() {
    use app::protocol::battle::{
        Action, BATTLES_PATH, BattleEvent, DUNGEONS_PATH, Effect, EventKind, Outcome, TurnRequest,
        battle_flee_path, battle_path, battle_turn_path,
    };
    assert_eq!(DUNGEONS_PATH, "/api/dungeons");
    assert_eq!(BATTLES_PATH, "/api/battles");
    assert_eq!(battle_path(7), "/api/battles/7");
    assert_eq!(battle_turn_path(7), "/api/battles/7/turn");
    assert_eq!(battle_flee_path(7), "/api/battles/7/flee");
    let turn: TurnRequest =
        serde_json::from_value(json!({"turn": 3, "action": {"kind": "swap", "to": 1}})).unwrap();
    assert_eq!(turn.action, Action::Swap { to: 1 });
    for (action, kind) in [
        (Action::Strike, "strike"),
        (Action::Burst, "burst"),
        (Action::Brace, "brace"),
        (Action::Heart, "heart"),
    ] {
        assert_eq!(serde_json::to_value(action).unwrap(), json!({"kind": kind}));
    }
    let event = BattleEvent {
        kind: EventKind::SendIn,
        side: 1,
        fighter: 2,
        target: Some(0),
        damage: 4,
        effect: Some(Effect::Strong),
        braced: false,
        health_after: 9,
    };
    assert_eq!(
        serde_json::to_value(event).unwrap(),
        json!({"kind": "send_in", "side": 1, "fighter": 2, "target": 0, "damage": 4,
               "effect": "strong", "braced": false, "health_after": 9})
    );
    assert_eq!(serde_json::to_value(Outcome::Fled).unwrap(), json!("fled"));
    assert_eq!(
        serde_json::to_value(ErrorCode::DungeonLocked).unwrap(),
        json!("dungeon_locked")
    );
    assert_eq!(
        serde_json::to_value(ErrorCode::StaleTurn).unwrap(),
        json!("stale_turn")
    );
}

#[test]
fn hub_shapes() {
    use app::protocol::hub::{InstanceStatus, RegisterInstance, signed_text};
    let register: RegisterInstance = serde_json::from_value(json!({
        "domain": "home.example.org", "email": "me@example.org",
        "name": "Home", "public_key": "AAAA"
    }))
    .unwrap();
    assert_eq!(register.domain, "home.example.org");
    let status = InstanceStatus {
        instance: 3,
        domain: "home.example.org".into(),
        name: "Home".into(),
        verified: true,
        probation_until_ms: Some(10),
        ranked: false,
    };
    assert_eq!(
        serde_json::to_value(status).unwrap(),
        json!({"instance": 3, "domain": "home.example.org", "name": "Home",
               "verified": true, "probation_until_ms": 10, "ranked": false})
    );
    assert_eq!(
        signed_text("status", 5, "n", "ab"),
        "household-hub/1\nstatus\n5\nn\nab"
    );
    for (code, text) in [
        (ErrorCode::HubUnavailable, "hub_unavailable"),
        (ErrorCode::BadSignature, "bad_signature"),
        (ErrorCode::InstanceBanned, "instance_banned"),
        (ErrorCode::DomainCheckFailed, "domain_check_failed"),
        (ErrorCode::NotRanked, "not_ranked"),
        (ErrorCode::Implausible, "implausible"),
        (ErrorCode::NotOptedIn, "not_opted_in"),
        (ErrorCode::AlreadyClaimed, "already_claimed"),
        (ErrorCode::NotFriends, "not_friends"),
        (ErrorCode::DailyLimit, "daily_limit"),
    ] {
        assert_eq!(serde_json::to_value(code).unwrap(), json!(text));
    }
}

#[test]
fn online_shapes() {
    use app::protocol::online::{ConnectHub, OnlineResponse};
    let connect: ConnectHub = serde_json::from_value(json!({
        "url": "https://hub.example.org", "domain": "home.example.org",
        "email": "admin@example.org", "name": "Friends"
    }))
    .unwrap();
    assert_eq!(connect.url, "https://hub.example.org");
    assert!(serde_json::from_value::<ConnectHub>(json!({"url": null, "name": "Friends"})).is_err());
    let online = OnlineResponse {
        available: true,
        opted_in: true,
        public_name: Some("Bea".into()),
        share_stats: false,
        friend_code: Some("ABCD2345".into()),
    };
    assert_eq!(
        serde_json::to_value(online).unwrap(),
        json!({"available": true, "opted_in": true, "public_name": "Bea",
               "share_stats": false, "friend_code": "ABCD2345"})
    );
}

#[test]
fn pvp_shapes() {
    use app::protocol::battle::Outcome;
    use app::protocol::hub::{Board, DuelSummary, Scope};
    assert_eq!(serde_json::to_value(Board::Pvp).unwrap(), json!("pvp"));
    assert_eq!(
        serde_json::to_value(Scope::Instance).unwrap(),
        json!("instance")
    );
    let summary = DuelSummary {
        id: 1,
        at_ms: 2,
        attacked: true,
        opponent: "Bea".into(),
        opponent_instance: "Friends".into(),
        outcome: Outcome::Won,
        ranked: true,
        rating_change: 16,
    };
    assert_eq!(
        serde_json::to_value(summary).unwrap(),
        json!({"id": 1, "at_ms": 2, "attacked": true, "opponent": "Bea",
               "opponent_instance": "Friends", "outcome": "won", "ranked": true,
               "rating_change": 16})
    );
}

#[test]
fn league_shapes() {
    use app::protocol::hub::{Board, Reward, RewardKind};
    for (board, text) in [
        (Board::TasksDone, "tasks_done"),
        (Board::MealsCooked, "meals_cooked"),
        (Board::QuestsDone, "quests_done"),
        (Board::Season, "season"),
    ] {
        assert_eq!(serde_json::to_value(board).unwrap(), json!(text));
        assert!(!board.verified());
    }
    let reward = Reward {
        kind: RewardKind::Piece,
        key: "fireplace".into(),
    };
    assert_eq!(
        serde_json::to_value(reward).unwrap(),
        json!({"kind": "piece", "key": "fireplace"})
    );
}

#[test]
fn social_shapes() {
    use app::protocol::hub::{TradeItem, TradeKind, TradeMove, TradeStatus};
    let item: TradeItem =
        serde_json::from_value(json!({"kind": "creature", "key": "mossling", "count": 1})).unwrap();
    assert_eq!(item.kind, TradeKind::Creature);
    assert_eq!(
        serde_json::to_value(TradeStatus::Declined).unwrap(),
        json!("declined")
    );
    assert_eq!(
        serde_json::to_value(TradeMove::Cancel).unwrap(),
        json!("cancel")
    );
}

#[test]
fn hub_world_shapes() {
    use app::protocol::hub::{Board, EventMetric, NewEvent, RewardKind};
    use app::protocol::online::{ONLINE_EVENTS_PATH, ONLINE_RAID_PATH, ONLINE_RECIPES_PATH};
    assert_eq!(ONLINE_EVENTS_PATH, "/api/online/events");
    assert_eq!(ONLINE_RAID_PATH, "/api/online/raid");
    assert_eq!(ONLINE_RECIPES_PATH, "/api/online/recipes");
    let event: NewEvent = serde_json::from_value(json!({
        "title": "Cook-off", "metric": "meals_cooked", "goal": 100,
        "starts_on": "2027-01-04", "weeks": 2,
        "reward": {"kind": "piece", "key": "fireplace"}
    }))
    .unwrap();
    assert_eq!(event.metric, EventMetric::MealsCooked);
    assert_eq!(event.reward.kind, RewardKind::Piece);
    assert_eq!(serde_json::to_value(Board::Raid).unwrap(), json!("raid"));
    assert!(Board::Raid.verified());
}
