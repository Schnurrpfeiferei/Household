//! What the service and the repository do, tested against Postgres through the
//! application, as `app::testing` builds it. Each test runs in a transaction
//! of its own that is never committed. Set `TEST_DATABASE_URL`.

use std::sync::Arc;

use laravel::testing::prelude::*;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use app::protocol::contact::{ContactFields, CreateContact};
use app::protocol::document::{CreateFolder, UpdateDocument, UpdateFolder, UploadQuery};
use app::protocol::household::{Household, Role};
use app::protocol::inventory::{CreateItem, ItemFields};
use app::protocol::meal::{AddPlanToList, CreateMeal, CreateMealPlan, MealFields};
use app::protocol::money::{
    BillFields, BudgetFields, CreateBill, CreateBudget, CreateExpense, CreateExpenseCategory,
    CreateReceipt, CreateSavingEntry, CreateSavingGoal, ExpenseFields, PayBill, ReceiptFields,
    ReceiptItem, Repeat, SavingEntryFields, SavingGoalFields, SetCurrency, Share, Split,
};
use app::protocol::note::{CreateNote, UpdateNote};
use app::protocol::pantry::{AddStaple, ResetPantry};
use app::protocol::profile::{Picture, Profile, ProfileUpdate};
use app::protocol::recipe::{
    CreateRecipe, Ingredient, IngredientGroup, RecipeFields, RecipeProblem, StepGroup,
};
use app::protocol::rest::{HistoryQuery, RegistrationMode, ServerSettings};
use app::protocol::secret::{SecretChange, SecretStatus};
use app::protocol::shopping::{
    AddRecipe, CreateShoppingItem, CreateShoppingList, ItemFields as ShoppingFields,
};
use app::protocol::task::{CreateTask, NewRepeat, RepeatKind, TaskSpace, UpdateTask};
use app::protocol::wishlist::{CreatePerson, CreateWish, WishFields};
use app::protocol::{ChannelId, ErrorCode, Uuid};
use app::repositories::{Inserted, InviteProblem, NewMessage, Repository, StoreError};
use app::{HouseholdService, ServiceConfig, ServiceError};

/// What every store does with invites, once `admin` has registered.
async fn invites(chat: &Arc<HouseholdService>, store: &Repository, admin: &str) {
    chat.update_settings(admin, closed_settings())
        .await
        .unwrap();
    let join = async |name: &str, token: &str| {
        let email = format!("{name}@example.org");
        chat.register(&email, "correct horse", Some(token)).await
    };
    let refused = |result: Result<_, ServiceError>, expected: InviteProblem| match result {
        Err(ServiceError::Store(StoreError::Invite(problem))) => assert_eq!(problem, expected),
        other => panic!("expected {expected:?}, got {:?}", other.map(|_: ()| ())),
    };
    let open = async || chat.invites(admin).await.unwrap().invites;

    let first = chat.create_invite(admin, None).await.unwrap();
    let second = chat.create_invite(admin, Some(1)).await.unwrap();
    assert!(first.invite.expires_at_ms > second.invite.expires_at_ms);
    assert_eq!(open().await, [second.invite.clone(), first.invite.clone()]);
    for days in [0, 366] {
        assert!(matches!(
            chat.create_invite(admin, Some(days)).await,
            Err(ServiceError::InvalidSetting)
        ));
    }
    chat.check_invite(&first.token).await.unwrap();
    refused(chat.check_invite("made up").await, InviteProblem::Unknown);
    refused(
        join("eve", "made up").await.map(drop),
        InviteProblem::Unknown,
    );

    // A registration that fails leaves the invite as it was.
    assert!(matches!(
        join("ada", &first.token).await,
        Err(ServiceError::Store(StoreError::EmailTaken))
    ));
    let carol = join("carol", &first.token).await.unwrap();
    assert!(!carol.is_admin);
    refused(chat.check_invite(&first.token).await, InviteProblem::Used);
    refused(
        join("dan", &first.token).await.map(drop),
        InviteProblem::Used,
    );
    assert_eq!(open().await, std::slice::from_ref(&second.invite));

    // Only the admin creates, lists and cancels.
    for token in [carol.token.as_str(), "nope"] {
        assert!(matches!(
            chat.create_invite(token, None).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.invites(token).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.cancel_invite(token, second.invite.id).await,
            Err(ServiceError::NotFound)
        ));
    }

    chat.cancel_invite(admin, second.invite.id).await.unwrap();
    chat.cancel_invite(admin, second.invite.id).await.unwrap();
    refused(
        chat.cancel_invite(admin, first.invite.id).await,
        InviteProblem::Used,
    );
    assert!(matches!(
        chat.cancel_invite(admin, 9999).await,
        Err(ServiceError::Store(StoreError::NoSuchInvite))
    ));
    refused(
        join("dan", &second.token).await.map(drop),
        InviteProblem::Cancelled,
    );
    assert!(open().await.is_empty());

    // Expiry, at a moment the store is told.
    let invite = store.create_invite("expiring", 1000, 2000).await.unwrap();
    assert_eq!(store.open_invites(1999).await.unwrap(), [invite]);
    assert!(store.open_invites(2000).await.unwrap().is_empty());
    store.check_invite("expiring", 1999).await.unwrap();
    let late = store
        .register("late@example.org", "hash", Some("expiring"), 2000)
        .await;
    assert!(matches!(
        late,
        Err(StoreError::Invite(InviteProblem::Expired))
    ));

    // With open registration no link is needed, but one given still has to
    // work, and is used up.
    let spare = chat.create_invite(admin, None).await.unwrap();
    let anyone = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(admin, anyone).await.unwrap();
    refused(
        join("dan", &second.token).await.map(drop),
        InviteProblem::Cancelled,
    );
    chat.register("dan@example.org", "correct horse", None)
        .await
        .unwrap();
    assert_eq!(open().await, [spare.invite]);
    join("erin", &spare.token).await.unwrap();
    assert!(open().await.is_empty());

    // However many use one link at once, it creates one account.
    chat.update_settings(admin, closed_settings())
        .await
        .unwrap();
    let shared = chat.create_invite(admin, None).await.unwrap().token;
    let tries = (0..8).map(|i| {
        let (chat, token) = (chat.clone(), shared.clone());
        laravel::task::spawn(async move {
            let email = format!("racer{i}@example.org");
            chat.register(&email, "correct horse", Some(&token)).await
        })
    });
    let results = futures_collect(tries).await;
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(results.iter().all(|r| matches!(
        r,
        Ok(_) | Err(ServiceError::Store(StoreError::Invite(InviteProblem::Used)))
    )));
}

/// What every store does with households. `ada` is signed in already; the
/// others register here.
async fn households(chat: &HouseholdService, store: &Repository, ada: &str) {
    chat.update_settings(
        ada,
        ServerSettings {
            registration: RegistrationMode::Open,
        },
    )
    .await
    .unwrap();
    let join = async |name: &str| {
        let email = format!("home-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, carol) = (join("bob").await, join("carol").await);
    let (bo, cy) = (bob.token.as_str(), carol.token.as_str());
    let me = chat.authenticate(ada).await.unwrap();
    let ada_id = me.id;

    for name in ["", "   ", &"x".repeat(61), "a\nb"] {
        assert!(matches!(
            chat.create_household(ada, name).await,
            Err(ServiceError::InvalidName)
        ));
    }
    let home = chat.create_household(ada, " Maple Street ").await.unwrap();
    assert_eq!(
        (home.name.as_str(), home.role),
        ("Maple Street", Role::Owner)
    );
    let garden = chat.create_household(ada, "Garden").await.unwrap();
    assert_eq!(
        chat.households(ada).await.unwrap().households,
        [home.clone(), garden.clone()]
    );

    let invite = async |days| {
        chat.create_household_invite(ada, home.id, days)
            .await
            .unwrap()
    };
    let refused = |result: Result<Household, ServiceError>, expected: InviteProblem| match result {
        Err(ServiceError::Store(StoreError::Invite(problem))) => assert_eq!(problem, expected),
        other => panic!("expected {expected:?}, got {other:?}"),
    };
    let first = invite(None).await;
    let second = invite(Some(1)).await;
    assert!(first.invite.expires_at_ms > second.invite.expires_at_ms);
    assert!(matches!(
        chat.create_household_invite(ada, home.id, Some(0)).await,
        Err(ServiceError::InvalidSetting)
    ));

    // A stranger learns nothing: it is as if there were no such household.
    let hidden = |result: Result<(), ServiceError>| {
        let error = result.expect_err("a stranger is refused");
        assert_eq!(error.code(), ErrorCode::NotFound, "{error}");
    };
    for id in [home.id, 9999] {
        hidden(chat.household(bo, id).await.map(drop));
        hidden(chat.create_household_invite(bo, id, None).await.map(drop));
        hidden(chat.cancel_household_invite(bo, id, first.invite.id).await);
        hidden(chat.remove_member(bo, id, ada_id).await);
    }

    let offer = chat.preview_household_invite(&first.token).await.unwrap();
    assert_eq!(
        (offer.household.as_str(), offer.invited_by.as_str()),
        ("Maple Street", me.name.as_str())
    );
    assert!(offer.registration_open);

    // An owner's own link is not used up.
    let own = chat.accept_household_invite(ada, &first.token).await;
    assert_eq!(own.unwrap(), home);

    // One link admits one person, however many accept at once, and again for
    // the one who got in.
    let (b, c) = tokio::join!(
        chat.accept_household_invite(bo, &first.token),
        chat.accept_household_invite(cy, &first.token),
    );
    let (winner, loser, late) = match (b, c) {
        (Ok(_), Err(error)) => (bo, cy, error),
        (Err(error), Ok(_)) => (cy, bo, error),
        other => panic!("exactly one gets in, got {other:?}"),
    };
    refused(Err(late), InviteProblem::Used);
    let joined = chat.accept_household_invite(winner, &first.token).await;
    assert_eq!(joined.unwrap().role, Role::Member);
    assert!(matches!(
        chat.preview_household_invite(&first.token).await,
        Err(ServiceError::Store(StoreError::Invite(InviteProblem::Used)))
    ));
    refused(
        chat.accept_household_invite(loser, "made up").await,
        InviteProblem::Unknown,
    );
    // A household invite is not a server invite, nor the other way round.
    assert!(chat.check_invite(&second.token).await.is_err());

    // Members see each other, but neither invites nor removes.
    let seen = chat.household(winner, home.id).await.unwrap();
    assert_eq!(seen.members.len(), 2);
    assert_eq!(seen.members[0].name, me.name);
    assert!(seen.invites.is_empty(), "only owners see invites");
    for result in [
        chat.create_household_invite(winner, home.id, None)
            .await
            .map(drop),
        chat.cancel_household_invite(winner, home.id, second.invite.id)
            .await,
        chat.remove_member(winner, home.id, ada_id).await,
    ] {
        assert!(matches!(
            result,
            Err(ServiceError::Store(StoreError::NotOwner))
        ));
    }
    let listed = chat.household(ada, home.id).await.unwrap().invites;
    assert_eq!(listed, std::slice::from_ref(&second.invite));

    // An invite of one household cannot be cancelled through another.
    assert!(matches!(
        chat.cancel_household_invite(ada, garden.id, second.invite.id)
            .await,
        Err(ServiceError::Store(StoreError::NoSuchInvite))
    ));
    chat.cancel_household_invite(ada, home.id, second.invite.id)
        .await
        .unwrap();
    refused(
        chat.accept_household_invite(loser, &second.token).await,
        InviteProblem::Cancelled,
    );
    assert!(matches!(
        chat.cancel_household_invite(ada, home.id, first.invite.id)
            .await,
        Err(ServiceError::Store(StoreError::Invite(InviteProblem::Used)))
    ));

    // The only owner stays while there are others.
    assert!(matches!(
        chat.remove_member(ada, home.id, ada_id).await,
        Err(ServiceError::Store(StoreError::OwnerMustStay))
    ));
    assert_eq!(chat.household(ada, home.id).await.unwrap().members.len(), 2);

    // A removed member is out at once, and the used link does not let them back.
    let member = chat.authenticate(winner).await.unwrap().id;
    chat.remove_member(ada, home.id, member).await.unwrap();
    hidden(chat.household(winner, home.id).await.map(drop));
    refused(
        chat.accept_household_invite(winner, &first.token).await,
        InviteProblem::Used,
    );
    assert!(matches!(
        chat.remove_member(ada, home.id, member).await,
        Err(ServiceError::Store(StoreError::NoSuchMember))
    ));

    // An invite past its time admits nobody and is no longer listed.
    let stale = "0".repeat(64);
    store
        .create_household_invite(ada_id, home.id, &stale, 0, 1)
        .await
        .unwrap();
    assert!(matches!(
        store.accept_household_invite(member, &stale, 2).await,
        Err(StoreError::Invite(InviteProblem::Expired))
    ));
    assert!(matches!(
        store.household_offer(&stale, 2).await,
        Err(StoreError::Invite(InviteProblem::Expired))
    ));
    assert!(
        chat.household(ada, home.id)
            .await
            .unwrap()
            .invites
            .is_empty()
    );

    // A new link does. Members leave by themselves.
    let third = invite(None).await;
    chat.accept_household_invite(winner, &third.token)
        .await
        .unwrap();
    chat.remove_member(winner, home.id, member).await.unwrap();
    assert!(chat.households(winner).await.unwrap().households.is_empty());

    // The last one to leave takes the household and its links along.
    let open = invite(None).await;
    chat.remove_member(ada, home.id, ada_id).await.unwrap();
    assert_eq!(chat.households(ada).await.unwrap().households, [garden]);
    refused(
        chat.accept_household_invite(loser, &open.token).await,
        InviteProblem::Unknown,
    );
}

fn closed_settings() -> ServerSettings {
    ServerSettings {
        registration: RegistrationMode::Invite,
    }
}

async fn suite(chat: Arc<HouseholdService>) {
    let store = Repository;
    let ada = chat
        .register(" Ada@Example.org ", "correct horse", None)
        .await
        .unwrap();
    assert!(ada.is_admin, "the first account is the admin");
    assert_eq!(ada.user.name, "", "nothing of the email is shown");
    let again = chat
        .login("ada@example.org", "correct horse")
        .await
        .unwrap();
    assert_eq!(ada.user, again.user);
    assert_ne!(ada.token, again.token);
    assert_eq!(chat.authenticate(&ada.token).await.unwrap(), ada.user);
    assert!(matches!(
        chat.authenticate("nope").await,
        Err(ServiceError::Unauthorized)
    ));

    // Wrong password and unknown email are the same answer.
    assert!(matches!(
        chat.login("ada@example.org", "wrong password").await,
        Err(ServiceError::InvalidCredentials)
    ));
    assert!(matches!(
        chat.login("nobody@example.org", "correct horse").await,
        Err(ServiceError::InvalidCredentials)
    ));
    assert!(matches!(
        chat.register("bad", "correct horse", None).await,
        Err(ServiceError::InvalidEmail)
    ));
    assert!(matches!(
        chat.register("b@example.org", "short", None).await,
        Err(ServiceError::WeakPassword)
    ));
    // Bcrypt reads 72 bytes: a longer password would be cut short silently, so
    // it is refused, and so is one whose letters take more bytes than that.
    for password in ["x".repeat(73), "é".repeat(40)] {
        assert!(matches!(
            chat.register("b@example.org", &password, None).await,
            Err(ServiceError::WeakPassword)
        ));
    }

    // Registration follows the setting, which only the admin sees and changes.
    assert!(matches!(
        chat.register("bob@example.org", "hunter2hunter2", None)
            .await,
        Err(ServiceError::Store(StoreError::RegistrationClosed))
    ));
    assert_eq!(
        chat.settings(&ada.token).await.unwrap().registration,
        RegistrationMode::Invite
    );
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = chat
        .register("bob@example.org", "hunter2hunter2", None)
        .await
        .unwrap();
    assert!(!bob.is_admin);
    assert!(matches!(
        chat.register("BOB@example.org", "hunter2hunter2", None)
            .await,
        Err(ServiceError::Store(StoreError::EmailTaken))
    ));
    for token in [bob.token.as_str(), "nope"] {
        assert!(matches!(
            chat.settings(token).await,
            Err(ServiceError::NotFound)
        ));
        assert!(matches!(
            chat.update_settings(
                token,
                ServerSettings {
                    registration: RegistrationMode::Invite
                }
            )
            .await,
            Err(ServiceError::NotFound)
        ));
    }
    assert_eq!(
        chat.settings(&ada.token).await.unwrap().registration,
        RegistrationMode::Open
    );

    // Signing out ends the session. Changing the password ends the others.
    chat.logout(&bob.token).await.unwrap();
    assert!(chat.authenticate(&bob.token).await.is_err());
    let first = chat
        .login("bob@example.org", "hunter2hunter2")
        .await
        .unwrap();
    let second = chat
        .login("bob@example.org", "hunter2hunter2")
        .await
        .unwrap();
    assert!(matches!(
        chat.change_password(&first.token, "wrong password", "another password")
            .await,
        Err(ServiceError::InvalidCredentials)
    ));
    chat.change_password(&first.token, "hunter2hunter2", "another password")
        .await
        .unwrap();
    assert!(chat.authenticate(&first.token).await.is_ok());
    assert!(chat.authenticate(&second.token).await.is_err());
    assert!(
        chat.login("bob@example.org", "hunter2hunter2")
            .await
            .is_err()
    );
    chat.login("bob@example.org", "another password")
        .await
        .unwrap();
    // The longest password bcrypt reads whole is accepted, and one more is not.
    let longest = "x".repeat(72);
    chat.change_password(&first.token, "another password", &longest)
        .await
        .unwrap();
    assert!(matches!(
        chat.change_password(&first.token, &longest, &"x".repeat(73))
            .await,
        Err(ServiceError::WeakPassword)
    ));
    chat.change_password(&first.token, &longest, "another password")
        .await
        .unwrap();

    let channels = chat.channels().await.unwrap();
    let names: Vec<_> = channels.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, app::repositories::DEFAULT_CHANNELS);
    let general = channels[0].id;
    let random = channels[1].id;

    let message = |channel, text: &str, nonce| NewMessage {
        channel,
        author: ada.user.clone(),
        text: text.to_owned(),
        nonce: Uuid::from_u128(nonce),
        sent_at_ms: 1,
    };
    let created = |inserted| match inserted {
        Inserted::Created(event) => event.seq,
        Inserted::Duplicate(_) => panic!("a duplicate"),
    };
    assert_eq!(
        created(
            store
                .insert_message(message(general, "one", 1))
                .await
                .unwrap()
        ),
        1
    );
    assert_eq!(
        created(
            store
                .insert_message(message(random, "two", 2))
                .await
                .unwrap()
        ),
        2
    );
    // A duplicate nonce returns the original and stores nothing.
    assert!(matches!(
        store.insert_message(message(general, "one", 1)).await.unwrap(),
        Inserted::Duplicate(original) if original.seq == 1
    ));
    assert!(matches!(
        store
            .insert_message(message(ChannelId(999), "lost", 3))
            .await,
        Err(StoreError::UnknownChannel)
    ));
    // The failed insert consumed no sequence number.
    assert_eq!(
        created(
            store
                .insert_message(message(general, "three", 5))
                .await
                .unwrap()
        ),
        3
    );

    let query = |before, limit| HistoryQuery {
        before,
        limit: Some(limit),
    };
    let page = chat.history(general, query(None, 1)).await.unwrap();
    assert_eq!(page.messages[0].msg.text, "three");
    assert!(page.has_more);
    let page = chat.history(general, query(Some(3), 10)).await.unwrap();
    assert_eq!(page.messages.len(), 1);
    assert_eq!(page.messages[0].msg.author, ada.user);
    assert!(!page.has_more);

    profiles(&chat, &ada.token).await;
    // Messages go by the author's handle, old ones included.
    let page = chat.history(general, query(None, 1)).await.unwrap();
    assert_eq!(page.messages[0].msg.author.name, "ada_l");
    let ada = chat
        .login("ada@example.org", "correct horse")
        .await
        .unwrap();
    assert_eq!(ada.user.name, "ada_l");

    invites(&chat, &store, &ada.token).await;
    households(&chat, &store, &ada.token).await;
    tasks(&chat, &ada.token).await;
    contacts(&chat, &ada.token).await;
    inventory(&chat, &ada.token).await;
    wishlists(&chat, &ada.token).await;
    documents(&chat, &ada.token).await;
    recipes(&chat, &ada.token).await;
    shopping(&chat, &ada.token).await;
    pantry(&chat, &ada.token).await;
    meals(&chat, &ada.token).await;
    money(&chat, &ada.token).await;
    notes(&chat, &ada.token).await;
    routines(&chat, &ada.token).await;
    calendar(&chat, &ada.token).await;

    assert_eq!(chat.authenticate(&ada.token).await.unwrap(), ada.user);
}

fn new_contact(space: TaskSpace, name: &str) -> CreateContact {
    CreateContact {
        key: Uuid::new_v4(),
        space,
        fields: ContactFields {
            name: name.into(),
            ..ContactFields::default()
        },
    }
}

/// What every store does with contacts. Registration is open on entry.
async fn contacts(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("contacts-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Contacts Street").await.unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let before = chat.contacts(ada, 0).await.unwrap().head;

    // The server assigns the id and tidies the text; a repeated key changes nothing.
    let mut first = new_contact(TaskSpace::Personal, "  Dr. Weiss ");
    first.fields.phone = Some(" +49 30 1234 ".into());
    first.fields.note = Some("   ".into());
    let made = chat.create_contact(ada, first.clone()).await.unwrap();
    assert_eq!(made.fields.name, "Dr. Weiss");
    assert_eq!(made.fields.phone.as_deref(), Some("+49 30 1234"));
    assert_eq!(made.fields.note, None);
    assert!(made.version > before && !made.deleted);
    assert_eq!(chat.create_contact(ada, first.clone()).await.unwrap(), made);
    assert_eq!(
        chat.contacts(ada, before).await.unwrap().contacts,
        std::slice::from_ref(&made)
    );
    // The same key from someone else is a contact of their own.
    let theirs = chat.create_contact(ev, first).await.unwrap();
    assert_ne!(theirs.id, made.id);

    // Personal contacts are the owner's alone, and nobody else can tell they exist.
    assert!(chat.contacts(bo, before).await.unwrap().contacts.is_empty());
    let fields = ContactFields {
        name: "Mine".into(),
        ..ContactFields::default()
    };
    for token in [bo, ev] {
        assert!(matches!(
            chat.update_contact(token, made.id, fields.clone()).await,
            Err(ServiceError::Store(StoreError::NoSuchContact))
        ));
        assert!(matches!(
            chat.delete_contact(token, made.id).await,
            Err(ServiceError::Store(StoreError::NoSuchContact))
        ));
    }

    // Editing replaces every field; the same fields again change nothing.
    let mut edited = fields.clone();
    edited.email = Some("weiss@praxis.example".into());
    let updated = chat
        .update_contact(ada, made.id, edited.clone())
        .await
        .unwrap();
    assert_eq!(updated.fields, edited);
    assert!(updated.version > made.version);
    assert_eq!(
        chat.update_contact(ada, made.id, edited).await.unwrap(),
        updated
    );

    // A refused email changes nothing.
    for email in ["nope", "a@b", "a b@example.org"] {
        let mut bad = fields.clone();
        bad.email = Some(email.into());
        assert!(matches!(
            chat.update_contact(ada, made.id, bad.clone()).await,
            Err(ServiceError::InvalidContactEmail)
        ));
        assert!(matches!(
            chat.create_contact(
                ada,
                CreateContact {
                    key: Uuid::new_v4(),
                    space: TaskSpace::Personal,
                    fields: bad
                }
            )
            .await,
            Err(ServiceError::InvalidContactEmail)
        ));
    }
    let mut bad = fields.clone();
    bad.phone = Some("call me".into());
    assert!(matches!(
        chat.update_contact(ada, made.id, bad).await,
        Err(ServiceError::InvalidContactPhone)
    ));
    for name in ["", "  ", "a\nb"] {
        assert!(matches!(
            chat.create_contact(ada, new_contact(TaskSpace::Personal, name))
                .await,
            Err(ServiceError::InvalidContactName)
        ));
    }
    assert_eq!(
        chat.contacts(ada, updated.version).await.unwrap().contacts,
        []
    );

    // A household's members all see and change its contacts; others do not.
    let shared = chat
        .create_contact(ada, new_contact(space, "Plumber"))
        .await
        .unwrap();
    assert_eq!(
        chat.contacts(bo, before).await.unwrap().contacts,
        std::slice::from_ref(&shared)
    );
    assert!(
        chat.contacts(ev, 0)
            .await
            .unwrap()
            .contacts
            .iter()
            .all(|c| c.id != shared.id)
    );
    let renamed = chat
        .update_contact(
            bo,
            shared.id,
            ContactFields {
                name: "Plumber Ltd".into(),
                ..ContactFields::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(renamed.fields.name, "Plumber Ltd");
    assert!(matches!(
        chat.create_contact(ev, new_contact(space, "Sneak in"))
            .await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));

    // Deleting leaves an empty record that devices learn of, once.
    let gone = chat.delete_contact(ada, shared.id).await.unwrap();
    assert!(gone.deleted && gone.fields == ContactFields::default());
    assert!(gone.version > renamed.version);
    assert_eq!(chat.delete_contact(bo, shared.id).await.unwrap(), gone);
    assert_eq!(
        chat.contacts(bo, renamed.version).await.unwrap().contacts,
        std::slice::from_ref(&gone)
    );
    assert!(matches!(
        chat.update_contact(ada, shared.id, fields).await,
        Err(ServiceError::Store(StoreError::NoSuchContact))
    ));
    // Repeating the create with its key does not bring it back.
    assert_eq!(chat.contacts(ada, 0).await.unwrap().head, gone.version);
}

fn new_item(space: TaskSpace, name: &str) -> CreateItem {
    CreateItem {
        key: Uuid::new_v4(),
        space,
        fields: ItemFields {
            name: name.into(),
            quantity: 1,
            ..ItemFields::default()
        },
    }
}

/// What every store does with inventory items. Registration is open on entry.
async fn inventory(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("inventory-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat
        .create_household(ada, "Inventory Street")
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let before = chat.items(ada, 0).await.unwrap().head;

    // The server assigns the id and tidies the text; a repeated key changes nothing.
    let mut first = new_item(TaskSpace::Personal, "  Drill ");
    first.fields.place = Some(" Cellar ".into());
    first.fields.quantity = 2;
    first.fields.note = Some("   ".into());
    let made = chat.create_item(ada, first.clone()).await.unwrap();
    assert_eq!(made.fields.name, "Drill");
    assert_eq!(made.fields.place.as_deref(), Some("Cellar"));
    assert_eq!((made.fields.quantity, made.fields.note.clone()), (2, None));
    assert!(made.version > before && !made.deleted);
    assert_eq!(chat.create_item(ada, first.clone()).await.unwrap(), made);
    assert_eq!(
        chat.items(ada, before).await.unwrap().items,
        std::slice::from_ref(&made)
    );

    // A personal item is its owner's alone, and others cannot tell it exists.
    assert!(chat.items(bo, before).await.unwrap().items.is_empty());
    let fields = new_item(TaskSpace::Personal, "Mine").fields;
    for token in [bo, ev] {
        assert!(matches!(
            chat.update_item(token, made.id, fields.clone()).await,
            Err(ServiceError::Store(StoreError::NoSuchItem))
        ));
        assert!(matches!(
            chat.delete_item(token, made.id).await,
            Err(ServiceError::Store(StoreError::NoSuchItem))
        ));
    }

    // Editing replaces every field; the same fields again change nothing.
    let updated = chat
        .update_item(ada, made.id, fields.clone())
        .await
        .unwrap();
    assert_eq!(updated.fields, fields);
    assert!(updated.version > made.version);
    assert_eq!(
        chat.update_item(ada, made.id, fields.clone())
            .await
            .unwrap(),
        updated
    );

    // Refused input changes nothing.
    for quantity in [0, 1_000_001] {
        let mut bad = fields.clone();
        bad.quantity = quantity;
        assert!(matches!(
            chat.update_item(ada, made.id, bad).await,
            Err(ServiceError::InvalidItemQuantity)
        ));
    }
    for name in [
        "", "  ", "a
b",
    ] {
        assert!(matches!(
            chat.create_item(ada, new_item(TaskSpace::Personal, name))
                .await,
            Err(ServiceError::InvalidItemName)
        ));
    }
    assert_eq!(chat.items(ada, updated.version).await.unwrap().items, []);

    // A household's members all see and change its items; others do not.
    let shared = chat
        .create_item(ada, new_item(space, "Ladder"))
        .await
        .unwrap();
    assert_eq!(
        chat.items(bo, before).await.unwrap().items,
        std::slice::from_ref(&shared)
    );
    assert!(
        chat.items(ev, 0)
            .await
            .unwrap()
            .items
            .iter()
            .all(|i| i.id != shared.id)
    );
    let mut moved = shared.fields.clone();
    moved.place = Some("Garage".into());
    let moved = chat.update_item(bo, shared.id, moved).await.unwrap();
    assert_eq!(moved.fields.place.as_deref(), Some("Garage"));
    assert!(matches!(
        chat.create_item(ev, new_item(space, "Sneak in")).await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));

    // Deleting leaves an empty record that devices learn of, once.
    let gone = chat.delete_item(ada, shared.id).await.unwrap();
    assert!(gone.deleted && gone.fields == ItemFields::default());
    assert_eq!(chat.delete_item(bo, shared.id).await.unwrap(), gone);
    assert_eq!(
        chat.items(bo, moved.version).await.unwrap().items,
        std::slice::from_ref(&gone)
    );
    assert!(matches!(
        chat.update_item(ada, shared.id, fields).await,
        Err(ServiceError::Store(StoreError::NoSuchItem))
    ));
}

fn new_entry(space: TaskSpace, title: &str) -> app::protocol::calendar::CreateEntry {
    app::protocol::calendar::CreateEntry {
        key: Uuid::new_v4(),
        space,
        title: title.into(),
        color: "money".into(),
        day: "2026-12-24".into(),
    }
}

/// What every store does with calendar entries. Registration is open on entry.
async fn calendar(chat: &HouseholdService, ada: &str) {
    use app::protocol::calendar::UpdateEntry;
    let join = async |name: &str| {
        let email = format!("calendar-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Calendar Street").await.unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let before = chat.calendar(ada, 0).await.unwrap().head;

    // The server assigns the id and trims the title; a repeated key changes nothing.
    let first = new_entry(TaskSpace::Personal, "  Dentist ");
    let made = chat.create_entry(ada, first.clone()).await.unwrap();
    assert_eq!(
        (made.title.as_str(), made.day.as_str()),
        ("Dentist", "2026-12-24")
    );
    assert_eq!(made.owner, ada_id(chat, ada).await);
    let again = chat.create_entry(ada, first.clone()).await.unwrap();
    assert_eq!(again, made);
    assert_eq!(
        chat.calendar(ada, before).await.unwrap().entries,
        std::slice::from_ref(&made)
    );
    let theirs = chat.create_entry(ev, first).await.unwrap();
    assert_ne!(theirs.id, made.id, "keys are per account");

    // Personal entries are the owner's alone, and others cannot tell they exist.
    assert!(chat.calendar(bo, before).await.unwrap().entries.is_empty());
    let change = UpdateEntry {
        title: "Dentist at 9".into(),
        color: "home".into(),
        day: "2026-12-28".into(),
    };
    assert!(matches!(
        chat.update_entry(bo, made.id, change.clone()).await,
        Err(ServiceError::Store(StoreError::NoSuchEntry))
    ));
    assert!(matches!(
        chat.delete_entry(bo, made.id).await,
        Err(ServiceError::Store(StoreError::NoSuchEntry))
    ));
    let changed = chat
        .update_entry(ada, made.id, change.clone())
        .await
        .unwrap();
    assert!(changed.version > made.version);
    assert_eq!(
        (changed.color.as_str(), changed.day.as_str()),
        ("home", "2026-12-28")
    );
    let same = chat.update_entry(ada, made.id, change).await.unwrap();
    assert_eq!(same.version, changed.version, "nothing changed");

    // A household's members all see and change its entries; others do not.
    let shared = chat
        .create_entry(ada, new_entry(space, "Party"))
        .await
        .unwrap();
    assert_eq!(
        chat.calendar(bo, before).await.unwrap().entries,
        std::slice::from_ref(&shared)
    );
    assert!(
        chat.calendar(ev, 0)
            .await
            .unwrap()
            .entries
            .iter()
            .all(|e| e.id != shared.id)
    );
    let edit = UpdateEntry {
        title: "Party!".into(),
        color: "money".into(),
        day: "2026-12-25".into(),
    };
    let by_bob = chat
        .update_entry(bo, shared.id, edit.clone())
        .await
        .unwrap();
    assert_eq!(by_bob.owner, shared.owner, "the maker stays the owner");
    assert!(matches!(
        chat.update_entry(ev, shared.id, edit).await,
        Err(ServiceError::Store(StoreError::NoSuchEntry))
    ));
    assert!(matches!(
        chat.create_entry(ev, new_entry(space, "Sneak in")).await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));

    // Deleting leaves a tombstone that others learn of, and is repeatable.
    let gone = chat.delete_entry(bo, shared.id).await.unwrap();
    assert!(gone.deleted && gone.title.is_empty() && gone.version > by_bob.version);
    assert_eq!(chat.delete_entry(ada, shared.id).await.unwrap(), gone);
    let seen = chat.calendar(ada, by_bob.version).await.unwrap().entries;
    assert!(seen.iter().any(|e| e.id == shared.id && e.deleted));
    assert!(matches!(
        chat.update_entry(
            ada,
            shared.id,
            UpdateEntry {
                title: "x".into(),
                color: "money".into(),
                day: "2026-12-24".into(),
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchEntry))
    ));

    // Bad input.
    let long = "x".repeat(201);
    for title in ["", "  ", long.as_str(), "a\nb"] {
        assert!(matches!(
            chat.create_entry(ada, new_entry(TaskSpace::Personal, title))
                .await,
            Err(ServiceError::InvalidName)
        ));
    }
    let mut bad = new_entry(TaskSpace::Personal, "x");
    bad.color = "pink".into();
    assert!(matches!(
        chat.create_entry(ada, bad).await,
        Err(ServiceError::InvalidColor)
    ));
    for day in ["tomorrow", "2026-02-30", "+2026-01-02", "2026-1-2", ""] {
        let mut bad = new_entry(TaskSpace::Personal, "x");
        bad.day = day.into();
        assert!(
            matches!(
                chat.create_entry(ada, bad).await,
                Err(ServiceError::InvalidDueDay)
            ),
            "{day}"
        );
    }
}

async fn ada_id(chat: &HouseholdService, token: &str) -> app::protocol::UserId {
    chat.authenticate(token).await.unwrap().id
}

fn new_task(space: TaskSpace, title: &str) -> CreateTask {
    CreateTask {
        key: Uuid::new_v4(),
        space,
        title: title.into(),
        note: None,
        due: None,
        assignee: None,
        repeat: None,
    }
}

fn new_routine(space: TaskSpace, title: &str, every_days: u16) -> CreateTask {
    CreateTask {
        repeat: Some(NewRepeat {
            kind: RepeatKind::Plant,
            every_days,
        }),
        ..new_task(space, title)
    }
}

/// What every store does with recurring tasks. Registration is open on entry.
async fn routines(chat: &HouseholdService, ada: &str) {
    let bob = chat
        .register("routines-bob@example.org", "correct horse", None)
        .await
        .unwrap();
    let eve = chat
        .register("routines-eve@example.org", "correct horse", None)
        .await
        .unwrap();
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Routine Road").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);

    // Never checked until somebody checks it.
    let made = chat
        .create_task(ada, new_routine(space, "Ficus", 3))
        .await
        .unwrap();
    let repeat = made.repeat.clone().unwrap();
    assert_eq!((repeat.every_days, repeat.checked), (3, None));

    // One check is for the whole household, and a repeat of it changes nothing.
    let checked = chat
        .check_task(bo, made.id, Some("2026-03-02".into()))
        .await
        .unwrap();
    assert_eq!(
        checked.repeat.as_ref().unwrap().checked.as_deref(),
        Some("2026-03-02")
    );
    assert!(checked.version > made.version);
    assert_eq!(
        chat.check_task(ada, made.id, Some("2026-03-02".into()))
            .await
            .unwrap(),
        checked
    );

    // Taking back returns to the check before; the next check remembers this one.
    chat.check_task(ada, made.id, Some("2026-03-05".into()))
        .await
        .unwrap();
    let back = chat.check_task(ada, made.id, None).await.unwrap();
    assert_eq!(
        back.repeat.as_ref().unwrap().checked.as_deref(),
        Some("2026-03-02")
    );
    let back = chat.check_task(ada, made.id, None).await.unwrap();
    assert_eq!(back.repeat.as_ref().unwrap().checked, None);
    assert_eq!(chat.check_task(ada, made.id, None).await.unwrap(), back);

    // Editing keeps the checks; a task that does not recur has no interval.
    chat.check_task(ada, made.id, Some("2026-03-02".into()))
        .await
        .unwrap();
    let edited = chat
        .update_task(
            bo,
            made.id,
            UpdateTask {
                title: " Fig ".into(),
                note: Some("morning".into()),
                repeat: Some(NewRepeat {
                    kind: RepeatKind::Chore,
                    every_days: 365,
                }),
            },
        )
        .await
        .unwrap();
    let repeat = edited.repeat.unwrap();
    assert_eq!(edited.title, "Fig");
    assert_eq!(
        (repeat.kind, repeat.every_days, repeat.checked.as_deref()),
        (RepeatKind::Chore, 365, Some("2026-03-02"))
    );
    let plain = chat
        .create_task(ada, new_task(TaskSpace::Personal, "Pay rent"))
        .await
        .unwrap();
    let as_routine = UpdateTask {
        title: "Pay rent".into(),
        note: None,
        repeat: Some(NewRepeat {
            kind: RepeatKind::Pet,
            every_days: 2,
        }),
    };
    assert!(matches!(
        chat.update_task(ada, plain.id, as_routine).await,
        Err(ServiceError::Store(StoreError::NotRecurring))
    ));
    assert!(matches!(
        chat.check_task(ada, plain.id, Some("2026-03-02".into()))
            .await,
        Err(ServiceError::Store(StoreError::NotRecurring))
    ));

    // Someone outside the household cannot tell the task exists.
    assert!(matches!(
        chat.check_task(ev, made.id, Some("2026-03-02".into()))
            .await,
        Err(ServiceError::Store(StoreError::NoSuchTask))
    ));
    assert!(matches!(
        chat.delete_task(ev, made.id).await,
        Err(ServiceError::Store(StoreError::NoSuchTask))
    ));

    // Deleting is told to everyone who sees it, and then it is gone.
    let deleted = chat.delete_task(bo, made.id).await.unwrap();
    assert!(deleted.deleted && deleted.version > edited.version);
    assert_eq!(chat.delete_task(ada, made.id).await.unwrap(), deleted);
    assert!(
        chat.tasks(ada, edited.version)
            .await
            .unwrap()
            .tasks
            .iter()
            .any(|t| t.id == made.id && t.deleted)
    );
    assert!(matches!(
        chat.check_task(ada, made.id, Some("2026-03-09".into()))
            .await,
        Err(ServiceError::Store(StoreError::NoSuchTask))
    ));

    // Bad input.
    for every in [0, 366] {
        assert!(matches!(
            chat.create_task(ada, new_routine(space, "x", every)).await,
            Err(ServiceError::InvalidInterval)
        ));
    }
    let mut bad = new_routine(space, "x", 1);
    bad.due = Some("2026-03-02".into());
    assert!(matches!(
        chat.create_task(ada, bad).await,
        Err(ServiceError::InvalidInterval)
    ));
    let other = chat
        .create_task(ada, new_routine(space, "Cat", 1))
        .await
        .unwrap();
    for day in ["today", "2026-02-30", "+2026-03-02"] {
        assert!(matches!(
            chat.check_task(ada, other.id, Some(day.into())).await,
            Err(ServiceError::InvalidDueDay)
        ));
    }
}

/// What every store does with tasks. Registration is open on entry.
async fn tasks(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("tasks-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Tasks Street").await.unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let before = chat.tasks(ada, 0).await.unwrap().head;

    // The server assigns the id; a repeated key changes nothing.
    let first = new_task(TaskSpace::Personal, "  Pay rent ");
    let made = chat.create_task(ada, first.clone()).await.unwrap();
    assert_eq!(made.title, "Pay rent");
    assert!(made.version > before && !made.done);
    let again = chat.create_task(ada, first.clone()).await.unwrap();
    assert_eq!(again, made);
    assert_eq!(
        chat.tasks(ada, before).await.unwrap().tasks,
        std::slice::from_ref(&made)
    );
    // The same key from someone else is a task of their own.
    let theirs = chat.create_task(ev, first).await.unwrap();
    assert_ne!(theirs.id, made.id);

    // Personal tasks are the owner's alone, and nobody else can tell they exist.
    assert!(chat.tasks(bo, before).await.unwrap().tasks.is_empty());
    for token in [bo, ev] {
        assert!(matches!(
            chat.set_task_done(token, made.id, true).await,
            Err(ServiceError::Store(StoreError::NoSuchTask))
        ));
    }
    assert!(matches!(
        chat.set_task_done(ada, made.id + 1000, true).await,
        Err(ServiceError::Store(StoreError::NoSuchTask))
    ));

    // Ticking is idempotent and later changes win.
    let done = chat.set_task_done(ada, made.id, true).await.unwrap();
    assert!(done.done && done.version > made.version);
    let repeat = chat.set_task_done(ada, made.id, true).await.unwrap();
    assert_eq!(repeat, done);
    let reopened = chat.set_task_done(ada, made.id, false).await.unwrap();
    assert!(!reopened.done && reopened.version > done.version);
    let since = chat.tasks(ada, made.version).await.unwrap();
    assert_eq!(since.tasks, [reopened]);

    // A household's members all see and change its tasks; others do not.
    let mut chore = new_task(space, "Water the plants");
    chore.assignee = Some(bob.user.id);
    chore.due = Some("2026-12-24".into());
    chore.note = Some(" every other day ".into());
    let shared = chat.create_task(ada, chore).await.unwrap();
    assert_eq!(shared.assignee, Some(bob.user.id));
    assert_eq!(shared.note.as_deref(), Some("every other day"));
    assert_eq!(
        chat.tasks(bo, before).await.unwrap().tasks,
        std::slice::from_ref(&shared)
    );
    assert!(
        chat.tasks(ev, shared.version - 1)
            .await
            .unwrap()
            .tasks
            .iter()
            .all(|t| t.id != shared.id)
    );
    assert!(chat.set_task_done(bo, shared.id, true).await.unwrap().done);
    assert!(matches!(
        chat.set_task_done(ev, shared.id, true).await,
        Err(ServiceError::Store(StoreError::NoSuchTask))
    ));
    assert!(matches!(
        chat.create_task(ev, new_task(space, "Sneak in")).await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));

    // An assignee must be a member; personal tasks have none.
    let mut bad = new_task(space, "Cook");
    bad.assignee = Some(eve.user.id);
    assert!(matches!(
        chat.create_task(ada, bad).await,
        Err(ServiceError::Store(StoreError::InvalidAssignee))
    ));
    let mut bad = new_task(TaskSpace::Personal, "Cook");
    bad.assignee = Some(bob.user.id);
    assert!(matches!(
        chat.create_task(ada, bad).await,
        Err(ServiceError::Store(StoreError::InvalidAssignee))
    ));

    // Leaving takes the household's tasks out of sight.
    chat.remove_member(bo, home.id, bob.user.id).await.unwrap();
    assert!(
        chat.tasks(bo, 0)
            .await
            .unwrap()
            .tasks
            .iter()
            .all(|t| t.id != shared.id)
    );

    // Bad input.
    let long = "x".repeat(201);
    for title in ["", "  ", long.as_str(), "a\nb"] {
        assert!(matches!(
            chat.create_task(ada, new_task(TaskSpace::Personal, title))
                .await,
            Err(ServiceError::InvalidName)
        ));
    }
    for due in [
        "tomorrow",
        "2026-13-01",
        "2026-02-30",
        "+2026-01-02",
        "2026-1-2",
        "",
    ] {
        let mut bad = new_task(TaskSpace::Personal, "x");
        bad.due = Some(due.into());
        assert!(
            matches!(
                chat.create_task(ada, bad).await,
                Err(ServiceError::InvalidDueDay)
            ),
            "{due}"
        );
    }
    let mut bad = new_task(TaskSpace::Personal, "x");
    bad.note = Some("n".repeat(2001));
    assert!(matches!(
        chat.create_task(ada, bad).await,
        Err(ServiceError::NoteTooLong)
    ));
    assert!(matches!(
        chat.create_task("nope", new_task(TaskSpace::Personal, "x"))
            .await,
        Err(ServiceError::Unauthorized)
    ));
}

fn handle(value: &str) -> ProfileUpdate {
    ProfileUpdate {
        handle: Some(value.into()),
        ..ProfileUpdate::default()
    }
}

fn birthday(value: &str) -> ProfileUpdate {
    ProfileUpdate {
        birthday: Some(value.into()),
        ..ProfileUpdate::default()
    }
}

/// A 1 by 1 picture.
fn png() -> Vec<u8> {
    let mut file = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(1, 1)
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
    file.into_inner()
}

/// Ada ends up with the handle `ada_l`. Registration is open on entry.
async fn profiles(chat: &HouseholdService, ada: &str) {
    let bob = chat
        .login("bob@example.org", "another password")
        .await
        .unwrap();
    let bob = bob.token.as_str();
    assert_eq!(chat.profile(ada).await.unwrap(), Profile::default());
    assert!(matches!(
        chat.profile("nope").await,
        Err(ServiceError::Unauthorized)
    ));

    let all = ProfileUpdate {
        handle: Some(" Ada_L ".into()),
        first_name: Some(" Ada ".into()),
        middle_name: Some("Augusta".into()),
        surname: Some("Lovelace".into()),
        birthday: Some("1815-12-10".into()),
        language: Some("de".into()),
        format_locale: Some("de-AT".into()),
        currency: Some("EUR".into()),
        first_weekday: Some("monday".into()),
        unit_system: Some("imperial".into()),
    };
    assert!(matches!(
        chat.update_profile(
            ada,
            ProfileUpdate {
                unit_system: Some("furlongs".into()),
                ..ProfileUpdate::default()
            }
        )
        .await,
        Err(ServiceError::InvalidSetting)
    ));
    // One bad field refuses the whole change.
    assert!(matches!(
        chat.update_profile(ada, all.clone()).await,
        Err(ServiceError::InvalidBirthday)
    ));
    assert_eq!(chat.profile(ada).await.unwrap(), Profile::default());
    let all = ProfileUpdate {
        birthday: Some("1915-12-10".into()),
        ..all
    };
    let saved = chat.update_profile(ada, all).await.unwrap();
    assert_eq!(saved.handle.as_deref(), Some("ada_l"));
    assert_eq!(saved.first_name.as_deref(), Some("Ada"));
    assert_eq!(saved.birthday.as_deref(), Some("1915-12-10"));
    assert_eq!(chat.profile(ada).await.unwrap(), saved);
    assert_eq!(chat.profile(bob).await.unwrap(), Profile::default());

    // The same handle in capitals is taken, and a refusal changes nothing.
    let taken = ProfileUpdate {
        first_name: Some("Bob".into()),
        ..handle("ADA_L")
    };
    assert!(matches!(
        chat.update_profile(bob, taken).await,
        Err(ServiceError::Store(StoreError::HandleTaken))
    ));
    assert_eq!(chat.profile(bob).await.unwrap(), Profile::default());
    for bad in ["ab", "with space", "ümlaut", "", &"a".repeat(31)] {
        assert!(matches!(
            chat.update_profile(bob, handle(bad)).await,
            Err(ServiceError::InvalidHandle)
        ));
    }
    // Of two claims at the same moment, one wins.
    let (a, b) = tokio::join!(
        chat.update_profile(ada, handle("claimed")),
        chat.update_profile(bob, handle("claimed"))
    );
    assert_ne!(a.is_ok(), b.is_ok());
    chat.update_profile(bob, handle("bob")).await.unwrap();
    chat.update_profile(ada, handle("ada_l")).await.unwrap();

    assert!(matches!(
        chat.update_profile(ada, birthday("9999-01-01")).await,
        Err(ServiceError::BirthdayInFuture)
    ));
    for bad in ["1990-02-30", "12.04.1990", "1899-12-31"] {
        assert!(matches!(
            chat.update_profile(ada, birthday(bad)).await,
            Err(ServiceError::InvalidBirthday)
        ));
    }
    let required = ProfileUpdate {
        first_name: Some("  ".into()),
        ..ProfileUpdate::default()
    };
    assert!(matches!(
        chat.update_profile(ada, required).await,
        Err(ServiceError::InvalidName)
    ));

    // Everything else can be removed; absent fields stay.
    let removal = ProfileUpdate {
        middle_name: Some(String::new()),
        surname: Some(String::new()),
        birthday: Some(String::new()),
        language: Some(String::new()),
        format_locale: Some(String::new()),
        currency: Some(String::new()),
        first_weekday: Some(String::new()),
        unit_system: Some(String::new()),
        ..ProfileUpdate::default()
    };
    let left = chat.update_profile(ada, removal).await.unwrap();
    let expected = Profile {
        handle: Some("ada_l".into()),
        first_name: Some("Ada".into()),
        ..Profile::default()
    };
    assert_eq!(left, expected);

    // Pictures.
    let upload = |data: &[u8]| Picture {
        data: BASE64.encode(data),
    };
    assert!(matches!(
        chat.picture(ada).await,
        Err(ServiceError::NotFound)
    ));
    // The right first bytes do not make a picture.
    for bad in [&b"hello"[..], &png()[..20]] {
        assert!(matches!(
            chat.set_picture(ada, upload(bad)).await,
            Err(ServiceError::NotAnImage)
        ));
    }
    let mut huge = png();
    huge.resize(app::protocol::profile::MAX_PICTURE_BYTES + 1, 0);
    assert!(matches!(
        chat.set_picture(ada, upload(&huge)).await,
        Err(ServiceError::PictureTooLarge)
    ));
    let first = chat.set_picture(ada, upload(&png())).await.unwrap();
    assert_eq!(chat.picture(ada).await.unwrap(), upload(&png()));
    assert!(matches!(
        chat.picture(bob).await,
        Err(ServiceError::NotFound)
    ));
    let removed = chat.remove_picture(ada).await.unwrap();
    assert_eq!(removed.picture, None);
    let second = chat.set_picture(ada, upload(&png())).await.unwrap();
    assert_ne!(first.picture, second.picture, "a new picture, a new number");

    // Housemates see each other's picture and first name, strangers do not.
    let ada_user = ada_id(chat, ada).await;
    assert_eq!(
        chat.picture_of(ada, ada_user).await.unwrap(),
        upload(&png())
    );
    assert!(matches!(
        chat.picture_of(bob, ada_user).await,
        Err(ServiceError::NotFound)
    ));
    let home = chat.create_household(ada, "Pictures").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bob, &invite.token)
        .await
        .unwrap();
    assert_eq!(
        chat.picture_of(bob, ada_user).await.unwrap(),
        upload(&png())
    );
    let seen = chat.household(bob, home.id).await.unwrap().members;
    assert_eq!(seen[0].first_name.as_deref(), Some("Ada"));
    assert_eq!(seen[0].picture, second.picture);
    assert_eq!((seen[1].first_name.clone(), seen[1].picture), (None, None));
    let listed = chat.households(bob).await.unwrap().households;
    assert_eq!(listed[0].members[0].picture, second.picture);
    chat.remove_member(ada, home.id, ada_id(chat, bob).await)
        .await
        .unwrap();
    assert!(matches!(
        chat.picture_of(bob, ada_user).await,
        Err(ServiceError::NotFound)
    ));
    // Leaving as the last member removes the household, so later cases start
    // from the households they create themselves.
    chat.remove_member(ada, home.id, ada_user).await.unwrap();
}

#[laravel::test]
async fn behaviour(app: Application) {
    suite(app.resolve::<HouseholdService>().await.into()).await;
}

#[laravel::test]
async fn sessions_expire(_app: Application) {
    let config = ServiceConfig {
        session_ttl: std::time::Duration::from_millis(50),
        ..ServiceConfig::default()
    };
    let chat = HouseholdService::new(config).await.unwrap();
    let ada = chat
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    assert!(chat.authenticate(&ada.token).await.is_ok());
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(matches!(
        chat.authenticate(&ada.token).await,
        Err(ServiceError::Unauthorized)
    ));
}

/// Inside the test's transaction the registrations take turns, so this checks
/// the outcome, not the locking that makes it hold when they overlap.
#[laravel::test]
async fn simultaneous_first_registrations_make_one_admin(app: Application) {
    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let tries = (0..8).map(|i| {
        let chat = chat.clone();
        laravel::task::spawn(async move {
            chat.register(&format!("u{i}@example.org"), "correct horse", None)
                .await
        })
    });
    let results = futures_collect(tries).await;
    assert_eq!(
        results
            .iter()
            .filter(|r| r.as_ref().is_ok_and(|a| a.is_admin))
            .count(),
        1
    );
}

async fn futures_collect<T: Send + 'static>(
    handles: impl Iterator<Item = tokio::task::JoinHandle<T>>,
) -> Vec<T> {
    let mut out = Vec::new();
    for handle in handles {
        out.push(handle.await.unwrap());
    }
    out
}

fn new_note(space: TaskSpace, title: Option<&str>, text: Option<&str>) -> CreateNote {
    CreateNote {
        key: Uuid::new_v4(),
        space,
        created: 1_000,
        title: title.map(Into::into),
        text: text.map(Into::into),
    }
}

/// What every store does with notes. Registration is open on entry.
async fn notes(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("notes-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Notes Street").await.unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let before = chat.notes(ada, 0).await.unwrap().head;

    // The server assigns the id; a repeated key changes nothing; text is
    // tidied, and a text of white space is no text.
    let first = new_note(TaskSpace::Personal, Some(" Wi-Fi "), Some("  "));
    let made = chat.create_note(ada, first.clone()).await.unwrap();
    assert_eq!(
        (made.title.as_deref(), made.text.as_deref()),
        (Some("Wi-Fi"), None)
    );
    assert!(made.version > before);
    assert_eq!(chat.create_note(ada, first.clone()).await.unwrap(), made);
    assert_eq!(
        chat.notes(ada, before).await.unwrap().notes,
        std::slice::from_ref(&made)
    );
    // The same key from someone else is a note of their own.
    assert_ne!(chat.create_note(ev, first).await.unwrap().id, made.id);

    // A personal note is its owner's alone, and others cannot tell it exists.
    assert!(chat.notes(bo, before).await.unwrap().notes.is_empty());
    let edit = UpdateNote {
        title: None,
        text: Some("x".into()),
    };
    for token in [bo, ev] {
        assert!(matches!(
            chat.update_note(token, made.id, edit.clone()).await,
            Err(ServiceError::Store(StoreError::NoSuchNote))
        ));
        assert!(matches!(
            chat.delete_note(token, made.id).await,
            Err(ServiceError::Store(StoreError::NoSuchNote))
        ));
    }

    // Editing replaces both fields; the same edit again changes nothing.
    let edited = chat.update_note(ada, made.id, edit.clone()).await.unwrap();
    assert_eq!(
        (edited.title.as_deref(), edited.text.as_deref()),
        (None, Some("x"))
    );
    assert!(edited.version > made.version);
    assert_eq!(chat.update_note(ada, made.id, edit).await.unwrap(), edited);

    // A household's members all see and change its notes; others do not.
    let shared = chat
        .create_note(ada, new_note(space, None, Some("Packing list")))
        .await
        .unwrap();
    assert_eq!(chat.notes(bo, before).await.unwrap().notes.len(), 1);
    let theirs = UpdateNote {
        title: Some("Trip".into()),
        text: shared.text.clone(),
    };
    assert_eq!(
        chat.update_note(bo, shared.id, theirs)
            .await
            .unwrap()
            .title
            .as_deref(),
        Some("Trip")
    );
    assert!(matches!(
        chat.create_note(ev, new_note(space, None, Some("Sneak in")))
            .await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));

    // Deleting leaves a tombstone without text that devices can fetch; it is
    // idempotent, and the note cannot be edited afterwards.
    let gone = chat.delete_note(bo, shared.id).await.unwrap();
    assert!(gone.deleted && gone.title.is_none() && gone.text.is_none());
    assert_eq!(chat.delete_note(ada, shared.id).await.unwrap(), gone);
    let seen = chat.notes(ada, gone.version - 1).await.unwrap();
    assert_eq!(seen.notes, std::slice::from_ref(&gone));
    assert!(matches!(
        chat.update_note(
            ada,
            shared.id,
            UpdateNote {
                title: Some("again".into()),
                text: None
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchNote))
    ));

    // Bad input: nothing to save, and too much.
    for (title, text) in [(None, None), (Some("  "), Some("\n"))] {
        assert!(matches!(
            chat.create_note(ada, new_note(TaskSpace::Personal, title, text))
                .await,
            Err(ServiceError::NoteEmpty)
        ));
    }
    assert!(matches!(
        chat.update_note(
            ada,
            made.id,
            UpdateNote {
                title: None,
                text: None
            }
        )
        .await,
        Err(ServiceError::NoteEmpty)
    ));
    let long = "x".repeat(201);
    assert!(matches!(
        chat.create_note(ada, new_note(TaskSpace::Personal, Some(&long), None))
            .await,
        Err(ServiceError::InvalidName)
    ));
    let long = "x".repeat(20_001);
    assert!(matches!(
        chat.create_note(ada, new_note(TaskSpace::Personal, None, Some(&long)))
            .await,
        Err(ServiceError::NoteTextTooLong)
    ));
}

/// What every store does with people and wishes.
async fn wishlists(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("wishlist-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Gift Street").await.unwrap();
    let space = TaskSpace::Household(home.id);
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let wish = |space, title: &str, person| CreateWish {
        key: Uuid::new_v4(),
        space,
        fields: WishFields {
            title: title.into(),
            person,
            ..WishFields::default()
        },
    };

    // A person is made once per key, and tidied.
    let key = Uuid::new_v4();
    let new_person = |space, name: &str| CreatePerson {
        key,
        space,
        name: name.into(),
    };
    let mum = chat
        .create_person(ada, new_person(space, "  Mum "))
        .await
        .unwrap();
    assert_eq!(mum.name, "Mum");
    assert_eq!(
        chat.create_person(ada, new_person(space, "Mum"))
            .await
            .unwrap(),
        mum
    );
    assert!(matches!(
        chat.create_person(
            ada,
            CreatePerson {
                key: Uuid::new_v4(),
                space,
                name: "  ".into()
            }
        )
        .await,
        Err(ServiceError::InvalidWishTitle)
    ));
    // Others see household people only as members.
    assert_eq!(chat.people(bo, 0).await.unwrap().people.len(), 1);
    assert!(chat.people(ev, 0).await.unwrap().people.is_empty());
    assert!(matches!(
        chat.rename_person(ev, mum.id, "X".into()).await,
        Err(ServiceError::Store(StoreError::NoSuchWishlist))
    ));

    // A wish only belongs to a person of its own space.
    let mine = chat
        .create_person(
            ada,
            CreatePerson {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                name: "Dad".into(),
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        chat.create_wish(ada, wish(space, "Scarf", Some(mine.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidPerson))
    ));
    assert!(matches!(
        chat.create_wish(ada, wish(TaskSpace::Personal, "Scarf", Some(mum.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidPerson))
    ));
    assert!(matches!(
        chat.create_wish(ada, wish(space, "Scarf", Some(99_999_999)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidPerson))
    ));

    // A link with another scheme is refused.
    let mut bad = wish(space, "Book", None);
    for link in [
        "ftp://example.org",
        "javascript:alert(1)",
        "example.org",
        "https://",
    ] {
        bad.fields.link = Some(link.into());
        assert!(
            matches!(
                chat.create_wish(ada, bad.clone()).await,
                Err(ServiceError::InvalidWishLink)
            ),
            "{link}"
        );
    }
    bad.fields.link = Some(" HTTPS://example.org/a?b ".into());
    let book = chat.create_wish(ada, bad.clone()).await.unwrap();
    assert_eq!(book.fields.link.as_deref(), Some("HTTPS://example.org/a?b"));
    assert_eq!(chat.create_wish(ada, bad).await.unwrap(), book);

    // Moving a wish to a person, and marking it got.
    let scarf = chat
        .create_wish(ada, wish(space, "Scarf", Some(mum.id)))
        .await
        .unwrap();
    let mut fields = scarf.fields.clone();
    fields.got = true;
    let got = chat
        .update_wish(bo, scarf.id, fields.clone())
        .await
        .unwrap();
    assert!(got.fields.got && got.version > scarf.version);
    fields.person = None;
    assert_eq!(
        chat.update_wish(ada, scarf.id, fields.clone())
            .await
            .unwrap()
            .fields
            .person,
        None
    );
    fields.person = Some(mine.id);
    assert!(matches!(
        chat.update_wish(ada, scarf.id, fields).await,
        Err(ServiceError::Store(StoreError::InvalidPerson))
    ));

    // Deleting a person deletes their wishes.
    let socks = chat
        .create_wish(ada, wish(space, "Socks", Some(mum.id)))
        .await
        .unwrap();
    let gone = chat.delete_person(bo, mum.id).await.unwrap();
    assert!(gone.deleted && gone.name.is_empty());
    assert_eq!(chat.delete_person(ada, mum.id).await.unwrap(), gone);
    let wishes = chat.wishes(ada, 0).await.unwrap().wishes;
    let socks_now = wishes.iter().find(|w| w.id == socks.id).unwrap();
    assert!(socks_now.deleted && socks_now.fields == WishFields::default());
    // Wishes without that person stay.
    assert!(!wishes.iter().find(|w| w.id == book.id).unwrap().deleted);
    assert!(matches!(
        chat.create_wish(ada, wish(space, "Late", Some(mum.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidPerson))
    ));
}

/// How many files the documents folder holds.
fn stored_files() -> usize {
    std::fs::read_dir(app::testing::documents_dir())
        .map(|entries| entries.count())
        .unwrap_or(0)
}

/// What every store does with documents. Needs the documents folder of
/// `app::testing`.
async fn documents(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("documents-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, cy, eve) = (join("bob").await, join("cy").await, join("eve").await);
    let (bo, cy, ev) = (bob.token.as_str(), cy.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Paper Street").await.unwrap();
    for token in [bo, cy] {
        let invite = chat
            .create_household_invite(ada, home.id, None)
            .await
            .unwrap();
        chat.accept_household_invite(token, &invite.token)
            .await
            .unwrap();
    }
    let upload = |name: &str, household, folder| UploadQuery {
        name: name.into(),
        household,
        folder,
    };
    let pdf = "application/pdf";
    let before = stored_files();

    // A personal file is its uploader's alone; others cannot tell it exists.
    let mine = chat
        .upload_document(
            ada,
            upload("  ../../etc/passwd ", None, None),
            pdf,
            b"%PDF-1",
        )
        .await
        .unwrap();
    assert_eq!(
        (mine.name.as_str(), mine.size, mine.can_change),
        ("../../etc/passwd", 6, true)
    );
    assert_eq!(stored_files(), before + 1);
    // The name never reached a path: the only new file has a name the server made.
    let dir = app::testing::documents_dir();
    assert!(!dir.join("etc").exists() && !dir.parent().unwrap().join("etc").exists());
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(name.parse::<Uuid>().is_ok(), "{name}");
    }
    assert_eq!(chat.documents(ada).await.unwrap().documents.len(), 1);
    assert!(chat.documents(bo).await.unwrap().documents.is_empty());
    assert!(matches!(
        chat.download_document(bo, mine.id).await,
        Err(ServiceError::Store(StoreError::NoSuchDocument))
    ));
    assert!(matches!(
        chat.delete_document(ev, mine.id).await,
        Err(ServiceError::Store(StoreError::NoSuchDocument))
    ));
    let (_, bytes) = chat.download_document(ada, mine.id).await.unwrap();
    assert_eq!(bytes, b"%PDF-1");

    // Too large, wrong type, empty and unnamed files are refused, writing nothing.
    let settings = chat.documents(ada).await.unwrap();
    let big = vec![0u8; settings.max_bytes as usize + 1];
    assert!(matches!(
        chat.upload_document(ada, upload("big.pdf", None, None), pdf, &big)
            .await,
        Err(ServiceError::FileTooLarge)
    ));
    for kind in ["text/html", "application/x-msdownload", ""] {
        assert!(
            matches!(
                chat.upload_document(ada, upload("a", None, None), kind, b"x")
                    .await,
                Err(ServiceError::FileTypeNotAllowed)
            ),
            "{kind}"
        );
    }
    assert!(
        chat.upload_document(ada, upload("photo.png", None, None), "image/png", b"x")
            .await
            .is_ok()
    );
    assert!(matches!(
        chat.upload_document(ada, upload(" ", None, None), pdf, b"x")
            .await,
        Err(ServiceError::InvalidDocumentName)
    ));
    assert!(matches!(
        chat.upload_document(ada, upload("a", None, None), pdf, b"")
            .await,
        Err(ServiceError::BadRequest)
    ));
    assert_eq!(stored_files(), before + 2);

    // Deleting removes the file from disk.
    chat.delete_document(ada, mine.id).await.unwrap();
    assert_eq!(stored_files(), before + 1);

    // Household files: members see them, the uploader and owners change them.
    let shared = chat
        .upload_document(bo, upload("Lease", Some(home.id), None), pdf, b"lease")
        .await
        .unwrap();
    assert!(
        chat.documents(cy)
            .await
            .unwrap()
            .documents
            .iter()
            .any(|d| d.id == shared.id && !d.can_change)
    );
    assert!(
        chat.documents(ada)
            .await
            .unwrap()
            .documents
            .iter()
            .any(|d| d.id == shared.id && d.can_change)
    );
    assert!(chat.documents(ev).await.unwrap().documents.is_empty());
    assert_eq!(
        chat.download_document(cy, shared.id).await.unwrap().1,
        b"lease"
    );
    let rename = |name: &str, folder| UpdateDocument {
        name: name.into(),
        folder,
    };
    assert!(matches!(
        chat.update_document(cy, shared.id, rename("Mine now", None))
            .await,
        Err(ServiceError::Store(StoreError::NotUploader))
    ));
    assert!(matches!(
        chat.delete_document(cy, shared.id).await,
        Err(ServiceError::Store(StoreError::NotUploader))
    ));
    assert!(matches!(
        chat.upload_document(ev, upload("Sneak", Some(home.id), None), pdf, b"x")
            .await,
        Err(ServiceError::Store(StoreError::NoSuchHousehold))
    ));
    assert_eq!(
        chat.update_document(ada, shared.id, rename("Lease 2026", None))
            .await
            .unwrap()
            .name,
        "Lease 2026"
    );

    // Folders have a name and a colour, and hold files of their own space only.
    let folder = |space, name: &str, color: &str| CreateFolder {
        space,
        name: name.into(),
        color: color.into(),
    };
    let space = TaskSpace::Household(home.id);
    assert!(matches!(
        chat.create_folder(ada, folder(space, "Bad", "pink")).await,
        Err(ServiceError::InvalidColor)
    ));
    let contracts = chat
        .create_folder(bo, folder(space, " Contracts ", "home"))
        .await
        .unwrap();
    assert_eq!(contracts.name, "Contracts");
    let personal = chat
        .create_folder(ada, folder(TaskSpace::Personal, "Mine", "money"))
        .await
        .unwrap();
    assert!(matches!(
        chat.update_document(bo, shared.id, rename("Lease", Some(personal.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidFolder))
    ));
    assert!(matches!(
        chat.upload_document(ada, upload("x", None, Some(contracts.id)), pdf, b"x")
            .await,
        Err(ServiceError::Store(StoreError::InvalidFolder))
    ));
    chat.update_document(ada, shared.id, rename("Lease", Some(contracts.id)))
        .await
        .unwrap();
    let second = chat
        .upload_document(
            bo,
            upload("Insurance", Some(home.id), Some(contracts.id)),
            pdf,
            b"ins",
        )
        .await
        .unwrap();
    assert_eq!(second.folder, Some(contracts.id));
    assert!(matches!(
        chat.delete_folder(cy, contracts.id).await,
        Err(ServiceError::Store(StoreError::NotUploader))
    ));
    assert!(matches!(
        chat.update_folder(
            ev,
            contracts.id,
            UpdateFolder {
                name: "x".into(),
                color: "home".into()
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchDocument))
    ));
    // Deleting a folder deletes its files, from disk too.
    let on_disk = stored_files();
    assert_eq!(
        chat.delete_folder(ada, contracts.id)
            .await
            .unwrap()
            .documents,
        2
    );
    assert_eq!(stored_files(), on_disk - 2);
    assert!(chat.documents(bo).await.unwrap().documents.is_empty());
}

/// What every store does with recipes.
async fn recipes(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("recipes-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Kitchen Street").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let make = |space, title: &str| CreateRecipe {
        key: Uuid::new_v4(),
        space,
        fields: RecipeFields {
            title: title.into(),
            ..RecipeFields::default()
        },
    };

    // Sections, rows, tags and units are kept exactly; text is tidied.
    let mut pizza = make(TaskSpace::Personal, "  Pizza ");
    pizza.fields.servings = Some(4);
    pizza.fields.tags = vec!["italian".into(), "main".into(), "midday".into()];
    pizza.fields.ingredient_groups = vec![
        IngredientGroup {
            name: Some(" Dough ".into()),
            ingredients: vec![
                Ingredient {
                    name: " Flour ".into(),
                    amount: Some(500.0),
                    unit: Some("g".into()),
                    note: None,
                },
                Ingredient {
                    name: "  ".into(),
                    ..Ingredient::default()
                },
            ],
        },
        IngredientGroup {
            name: None,
            ingredients: vec![Ingredient {
                name: "Salt".into(),
                ..Ingredient::default()
            }],
        },
    ];
    pizza.fields.step_groups = vec![StepGroup {
        name: None,
        steps: vec![" Knead ".into(), "".into(), "Bake 30 minutes".into()],
    }];
    let made = chat.create_recipe(ada, pizza.clone()).await.unwrap();
    assert_eq!(made.fields.title, "Pizza");
    assert_eq!(
        made.fields.ingredient_groups[0].name.as_deref(),
        Some("Dough")
    );
    assert_eq!(made.fields.ingredient_groups[0].ingredients.len(), 1);
    assert_eq!(made.fields.ingredient_groups[1].ingredients[0].amount, None);
    assert_eq!(
        made.fields.step_groups[0].steps,
        ["Knead", "Bake 30 minutes"]
    );
    assert!(made.created > 0 && !made.deleted);
    assert_eq!(chat.create_recipe(ada, pizza.clone()).await.unwrap(), made);

    // Unlisted units and tags, bad amounts and a second meal tag are refused.
    let refused = async |change: &dyn Fn(&mut RecipeFields), expected: RecipeProblem| {
        let mut bad = make(TaskSpace::Personal, "Bad");
        bad.fields.ingredient_groups = vec![IngredientGroup {
            name: None,
            ingredients: vec![Ingredient {
                name: "x".into(),
                ..Ingredient::default()
            }],
        }];
        change(&mut bad.fields);
        match chat.create_recipe(ada, bad).await {
            Err(ServiceError::InvalidRecipe(problem)) => assert_eq!(problem, expected),
            other => panic!("expected {expected:?}, got {:?}", other.map(|r| r.id)),
        }
    };
    refused(
        &|f| f.ingredient_groups[0].ingredients[0].unit = Some("handful".into()),
        RecipeProblem::Unit,
    )
    .await;
    refused(&|f| f.tags = vec!["tasty".into()], RecipeProblem::Tag).await;
    refused(
        &|f| f.tags = vec!["breakfast".into(), "snack".into()],
        RecipeProblem::Tag,
    )
    .await;
    refused(
        &|f| f.tags = vec!["vegan".into(), "vegan".into()],
        RecipeProblem::Tag,
    )
    .await;
    refused(
        &|f| f.ingredient_groups[0].ingredients[0].amount = Some(0.0),
        RecipeProblem::Amount,
    )
    .await;
    refused(
        &|f| f.ingredient_groups[0].ingredients[0].amount = Some(-1.0),
        RecipeProblem::Amount,
    )
    .await;
    refused(&|f| f.servings = Some(0), RecipeProblem::Number).await;
    refused(&|f| f.title = "  ".into(), RecipeProblem::Title).await;
    assert_eq!(
        ServiceError::InvalidRecipe(RecipeProblem::Unit).code(),
        ErrorCode::InvalidUnit
    );

    // Only the owner sees a personal recipe; the household's members see theirs.
    assert!(chat.recipes(bo, 0).await.unwrap().recipes.is_empty());
    assert!(matches!(
        chat.update_recipe(bo, made.id, made.fields.clone()).await,
        Err(ServiceError::Store(StoreError::NoSuchRecipe))
    ));
    let shared = chat.create_recipe(ada, make(space, "Soup")).await.unwrap();
    assert_eq!(chat.recipes(bo, 0).await.unwrap().recipes.len(), 1);
    assert!(chat.recipes(ev, 0).await.unwrap().recipes.is_empty());
    let mut fields = shared.fields.clone();
    fields.cook_minutes = Some(20);
    let updated = chat
        .update_recipe(bo, shared.id, fields.clone())
        .await
        .unwrap();
    assert!(updated.version > shared.version);
    assert_eq!(
        chat.update_recipe(ada, shared.id, fields)
            .await
            .unwrap()
            .version,
        updated.version
    );
    let gone = chat.delete_recipe(bo, shared.id).await.unwrap();
    assert!(gone.deleted && gone.fields == RecipeFields::default());
    assert!(matches!(
        chat.update_recipe(ada, shared.id, updated.fields).await,
        Err(ServiceError::Store(StoreError::NoSuchRecipe))
    ));
}

/// What every store does with shopping lists and their items.
async fn shopping(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("shopping-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Market Street").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let new_list = |space, name: &str| CreateShoppingList {
        key: Uuid::new_v4(),
        space,
        name: name.into(),
    };
    let line =
        |space, list, name: &str, amount: Option<f64>, unit: Option<&str>| CreateShoppingItem {
            key: Uuid::new_v4(),
            space,
            fields: ShoppingFields {
                list,
                name: name.into(),
                amount,
                unit: unit.map(str::to_owned),
                ticked: false,
                shop: None,
            },
        };

    // A list is made once per key, tidied, and seen only by whoever may.
    let key = Uuid::new_v4();
    let same = |name: &str| CreateShoppingList {
        key,
        space,
        name: name.into(),
    };
    let weekly = chat
        .create_shopping_list(ada, same("  Weekly "))
        .await
        .unwrap();
    assert_eq!(weekly.name, "Weekly");
    assert!(weekly.can_delete);
    assert_eq!(
        chat.create_shopping_list(ada, same("Weekly"))
            .await
            .unwrap(),
        weekly
    );
    assert!(matches!(
        chat.create_shopping_list(ada, new_list(space, "  ")).await,
        Err(ServiceError::InvalidShoppingName)
    ));
    assert_eq!(chat.shopping_lists(bo, 0).await.unwrap().lists.len(), 1);
    assert!(!chat.shopping_lists(bo, 0).await.unwrap().lists[0].can_delete);
    assert!(chat.shopping_lists(ev, 0).await.unwrap().lists.is_empty());
    assert!(matches!(
        chat.rename_shopping_list(ev, weekly.id, "X".into()).await,
        Err(ServiceError::Store(StoreError::NoSuchShopping))
    ));
    assert_eq!(
        chat.rename_shopping_list(bo, weekly.id, "Groceries".into())
            .await
            .unwrap()
            .name,
        "Groceries"
    );

    // Items are tidied and refused when they make no sense.
    let flour = chat
        .create_shopping_item(
            bo,
            line(space, weekly.id, " Flour ", Some(100.0), Some("g")),
        )
        .await
        .unwrap();
    assert_eq!(flour.fields.name, "Flour");
    for (amount, unit) in [
        (Some(0.0), None),
        (Some(-1.0), None),
        (Some(f64::NAN), None),
        (None, Some("g")),
        (Some(1.0), Some("bucket")),
    ] {
        assert!(
            chat.create_shopping_item(bo, line(space, weekly.id, "X", amount, unit))
                .await
                .is_err()
        );
    }
    assert!(
        chat.create_shopping_item(ev, line(space, weekly.id, "X", None, None))
            .await
            .is_err()
    );
    let mine = chat
        .create_shopping_list(ada, new_list(TaskSpace::Personal, "Mine"))
        .await
        .unwrap();
    assert!(matches!(
        chat.create_shopping_item(ada, line(space, mine.id, "X", None, None))
            .await,
        Err(ServiceError::Store(StoreError::InvalidList))
    ));
    assert!(chat.shopping_items(bo, 0).await.unwrap().items.len() == 1);
    assert!(chat.shopping_items(ev, 0).await.unwrap().items.is_empty());

    // A recipe adds its ingredients, scaled, and merges into open lines.
    let ingredient = |name: &str, amount, unit: Option<&str>| Ingredient {
        name: name.into(),
        amount,
        unit: unit.map(str::to_owned),
        note: None,
    };
    let mut cake = CreateRecipe {
        key: Uuid::new_v4(),
        space,
        fields: RecipeFields {
            title: "Cake".into(),
            servings: Some(2),
            ..RecipeFields::default()
        },
    };
    cake.fields.ingredient_groups = vec![IngredientGroup {
        name: None,
        ingredients: vec![
            ingredient("flour", Some(200.0), Some("g")),
            ingredient("Flour", Some(1.0), Some("cup")),
            ingredient("Cinnamon", None, None),
            ingredient("Flour", Some(50.0), Some("g")),
        ],
    }];
    let cake = chat.create_recipe(ada, cake).await.unwrap();
    let report = chat
        .add_recipe_to_list(
            bo,
            weekly.id,
            AddRecipe {
                recipe: cake.id,
                servings: None,
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!((report.added, report.merged), (2, 2));
    let items = chat.shopping_items(bo, 0).await.unwrap().items;
    let find = |name: &str, unit: Option<&str>| {
        items
            .iter()
            .find(|i| {
                !i.deleted && i.fields.merge_name() == name && i.fields.unit.as_deref() == unit
            })
            .cloned()
    };
    // 100 g + 200 g + 50 g is one line; cups and grams stay apart.
    assert_eq!(find("flour", Some("g")).unwrap().fields.amount, Some(350.0));
    assert_eq!(find("flour", Some("cup")).unwrap().fields.amount, Some(1.0));
    assert_eq!(find("cinnamon", None).unwrap().fields.amount, None);
    assert_eq!(items.iter().filter(|i| !i.deleted).count(), 3);

    // Moving a line to a shop is kept and seen by the household, and a bad name is refused.
    let flour_g = find("flour", Some("g")).unwrap();
    let moved = ShoppingFields {
        shop: Some("aldi".into()),
        ..flour_g.fields.clone()
    };
    chat.update_shopping_item(bo, flour_g.id, moved.clone())
        .await
        .unwrap();
    let seen = chat.shopping_items(ada, 0).await.unwrap().items;
    assert_eq!(
        seen.iter()
            .find(|i| i.id == flour_g.id)
            .unwrap()
            .fields
            .shop,
        Some("aldi".into())
    );
    assert!(
        chat.update_shopping_item(
            bo,
            flour_g.id,
            ShoppingFields {
                shop: Some("Not Valid".into()),
                ..moved
            }
        )
        .await
        .is_err()
    );
    // A recipe never merges into a line in a shop: its flour becomes a new line.
    let report = chat
        .add_recipe_to_list(
            bo,
            weekly.id,
            AddRecipe {
                recipe: cake.id,
                servings: Some(2),
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!((report.added, report.merged), (1, 3));
    // Back on the default list; the extra line is removed to keep the rest as it was.
    let all = chat.shopping_items(bo, 0).await.unwrap().items;
    let extra = all
        .iter()
        .find(|i| {
            !i.deleted
                && i.fields.unit.as_deref() == Some("g")
                && i.fields.shop.is_none()
                && i.id != flour_g.id
        })
        .unwrap();
    chat.delete_shopping_item(bo, extra.id).await.unwrap();
    chat.update_shopping_item(
        bo,
        flour_g.id,
        ShoppingFields {
            shop: None,
            ..flour_g.fields.clone()
        },
    )
    .await
    .unwrap();
    // A ticked line is not merged into; scaling follows the servings.
    let mut ticked = find("flour", Some("g")).unwrap();
    ticked.fields.ticked = true;
    chat.update_shopping_item(ada, ticked.id, ticked.fields.clone())
        .await
        .unwrap();
    let report = chat
        .add_recipe_to_list(
            ada,
            weekly.id,
            AddRecipe {
                recipe: cake.id,
                servings: Some(4),
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(report.added, 1);
    let items = chat.shopping_items(ada, 0).await.unwrap().items;
    let flours: Vec<_> = items
        .iter()
        .filter(|i| !i.deleted && i.fields.unit.as_deref() == Some("g"))
        .collect();
    assert_eq!(flours.len(), 2);
    assert!(
        flours
            .iter()
            .any(|i| i.fields.ticked && i.fields.amount == Some(350.0))
    );
    assert!(
        flours
            .iter()
            .any(|i| !i.fields.ticked && i.fields.amount == Some(500.0))
    );
    // Things the caller cannot see are not found; a recipe for no servings is refused.
    assert!(matches!(
        chat.add_recipe_to_list(
            ev,
            weekly.id,
            AddRecipe {
                recipe: cake.id,
                servings: None,
                language: None
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchShopping))
    ));
    assert!(matches!(
        chat.add_recipe_to_list(
            bo,
            weekly.id,
            AddRecipe {
                recipe: cake.id + 1000,
                servings: None,
                language: None
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchRecipe))
    ));
    assert!(
        chat.add_recipe_to_list(
            bo,
            weekly.id,
            AddRecipe {
                recipe: cake.id,
                servings: Some(0),
                language: None,
            }
        )
        .await
        .is_err()
    );

    // Only whoever made a list or owns its household may delete it; its items go too.
    let theirs = chat
        .create_shopping_list(bo, new_list(space, "Bob's"))
        .await
        .unwrap();
    chat.create_shopping_item(bo, line(space, theirs.id, "Tea", None, None))
        .await
        .unwrap();
    assert!(matches!(
        chat.delete_shopping_list(bo, weekly.id).await,
        Err(ServiceError::Store(StoreError::NotUploader))
    ));
    let gone = chat.delete_shopping_list(ada, theirs.id).await.unwrap();
    assert!(gone.deleted && gone.name.is_empty());
    assert_eq!(
        chat.delete_shopping_list(bo, theirs.id).await.unwrap(),
        gone
    );
    let after = chat.shopping_items(bo, 0).await.unwrap().items;
    assert!(
        after
            .iter()
            .filter(|i| i.fields.list == theirs.id)
            .all(|i| i.deleted && i.fields.name.is_empty())
    );
    assert!(matches!(
        chat.create_shopping_item(bo, line(space, theirs.id, "Tea", None, None))
            .await,
        Err(ServiceError::Store(StoreError::InvalidList))
    ));
    let tea = after.iter().find(|i| i.fields.list == theirs.id).unwrap();
    assert!(matches!(
        chat.update_shopping_item(
            bo,
            tea.id,
            ShoppingFields {
                name: "Tea".into(),
                ..tea.fields.clone()
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::NoSuchShopping))
    ));
    // Changes after a version are told once.
    let head = chat.shopping_items(bo, 0).await.unwrap().head;
    assert!(
        chat.shopping_items(bo, head)
            .await
            .unwrap()
            .items
            .is_empty()
    );
}

/// What every store does with pantries and with leaving staples off lists.
async fn pantry(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("pantry-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Spice Street").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let names = |r: &app::protocol::pantry::PantryResponse| {
        r.staples.iter().map(|s| s.name.clone()).collect::<Vec<_>>()
    };

    // The first use starts from the defaults in the caller's language.
    let first = chat
        .pantry(ada, TaskSpace::Personal, Some("de".into()))
        .await
        .unwrap();
    assert!(names(&first).contains(&"Salz".to_owned()));
    // Another language does not change a pantry that exists.
    let again = chat
        .pantry(ada, TaskSpace::Personal, Some("fr".into()))
        .await
        .unwrap();
    assert_eq!(first, again);
    // The household has its own, in its own language; members share it, outsiders do not.
    let shared = chat.pantry(ada, space, None).await.unwrap();
    assert!(names(&shared).contains(&"Salt".to_owned()));
    assert_eq!(chat.pantry(bo, space, None).await.unwrap(), shared);
    assert!(chat.pantry(ev, space, None).await.is_err());

    // Adding tidies, ignores case and extra spaces for what is there, and removing works.
    let sea = chat
        .add_staple(
            ada,
            AddStaple {
                space,
                name: "  Sea   salt ".into(),
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(sea.name, "Sea salt");
    let twice = chat
        .add_staple(
            bo,
            AddStaple {
                space,
                name: "SEA SALT".into(),
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(twice.id, sea.id);
    assert!(matches!(
        chat.add_staple(
            ada,
            AddStaple {
                space,
                name: "   ".into(),
                language: None
            }
        )
        .await,
        Err(ServiceError::InvalidStapleName)
    ));
    assert!(matches!(
        chat.remove_staple(ev, sea.id).await,
        Err(ServiceError::Store(StoreError::NoSuchPantry))
    ));

    // A recipe leaves staples off a list: "salt" matches, "sea salt" does not.
    let list = chat
        .create_shopping_list(
            ada,
            CreateShoppingList {
                key: Uuid::new_v4(),
                space,
                name: "Pantry test".into(),
            },
        )
        .await
        .unwrap();
    let ingredient = |name: &str| Ingredient {
        name: name.into(),
        ..Ingredient::default()
    };
    let mut soup = CreateRecipe {
        key: Uuid::new_v4(),
        space,
        fields: RecipeFields {
            title: "Soup".into(),
            ..RecipeFields::default()
        },
    };
    soup.fields.ingredient_groups = vec![IngredientGroup {
        name: None,
        ingredients: vec![
            ingredient("  SALT "),
            ingredient("Sea  Salt"),
            ingredient("Carrots"),
            ingredient("Olive oil"),
        ],
    }];
    let soup = chat.create_recipe(ada, soup).await.unwrap();
    let add = || AddRecipe {
        recipe: soup.id,
        servings: None,
        language: None,
    };
    // "Sea salt" is a staple now, so only the carrots are left.
    let report = chat.add_recipe_to_list(ada, list.id, add()).await.unwrap();
    assert_eq!((report.added, report.merged), (1, 0));
    assert_eq!(report.skipped, ["SALT", "Sea Salt", "Olive oil"]);
    chat.remove_staple(ada, sea.id).await.unwrap();
    let report = chat.add_recipe_to_list(ada, list.id, add()).await.unwrap();
    assert_eq!(report.skipped, ["SALT", "Olive oil"]);
    assert_eq!((report.added, report.merged), (1, 1));
    // Lines typed by hand are never skipped.
    let by_hand = chat
        .create_shopping_item(
            ada,
            CreateShoppingItem {
                key: Uuid::new_v4(),
                space,
                fields: ShoppingFields {
                    list: list.id,
                    name: "Salt".into(),
                    ..ShoppingFields::default()
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(by_hand.fields.name, "Salt");

    // An emptied pantry stays empty; a reset brings the defaults back.
    for staple in chat.pantry(ada, space, None).await.unwrap().staples {
        chat.remove_staple(ada, staple.id).await.unwrap();
    }
    assert!(
        chat.pantry(bo, space, None)
            .await
            .unwrap()
            .staples
            .is_empty()
    );
    let report = chat.add_recipe_to_list(ada, list.id, add()).await.unwrap();
    assert!(report.skipped.is_empty());
    let reset = chat
        .reset_pantry(
            bo,
            ResetPantry {
                space,
                language: Some("it".into()),
            },
        )
        .await
        .unwrap();
    assert!(names(&reset).contains(&"Sale".to_owned()));
    assert!(
        chat.reset_pantry(
            ev,
            ResetPantry {
                space,
                language: None
            }
        )
        .await
        .is_err()
    );
}

/// What every store does with meal plans and meals.
async fn meals(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("meals-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Dinner Street").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let new_plan = |space, name: &str| CreateMealPlan {
        key: Uuid::new_v4(),
        space,
        name: name.into(),
    };

    // Plans are tidied, made once per key, and seen only by whoever may.
    let key = Uuid::new_v4();
    let week = chat
        .create_meal_plan(
            ada,
            CreateMealPlan {
                key,
                space,
                name: "  Week ".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(week.name, "Week");
    assert_eq!(
        chat.create_meal_plan(
            ada,
            CreateMealPlan {
                key,
                space,
                name: "Week".into()
            }
        )
        .await
        .unwrap(),
        week
    );
    assert!(matches!(
        chat.create_meal_plan(ada, new_plan(space, " ")).await,
        Err(ServiceError::InvalidPlanName)
    ));
    assert_eq!(chat.meal_plans(bo, 0).await.unwrap().plans.len(), 1);
    assert!(chat.meal_plans(ev, 0).await.unwrap().plans.is_empty());
    assert!(matches!(
        chat.rename_meal_plan(ev, week.id, "X".into()).await,
        Err(ServiceError::Store(StoreError::NoSuchMeal))
    ));

    // Recipes: one of the household, one personal.
    let recipe = |space, title: &str, flour: f64| {
        let mut r = CreateRecipe {
            key: Uuid::new_v4(),
            space,
            fields: RecipeFields {
                title: title.into(),
                servings: Some(2),
                ..RecipeFields::default()
            },
        };
        r.fields.ingredient_groups = vec![IngredientGroup {
            name: None,
            ingredients: vec![Ingredient {
                name: "Flour".into(),
                amount: Some(flour),
                unit: Some("g".into()),
                note: None,
            }],
        }];
        r
    };
    let soup = chat
        .create_recipe(ada, recipe(space, "Soup", 100.0))
        .await
        .unwrap();
    let bread = chat
        .create_recipe(ada, recipe(space, "Bread", 500.0))
        .await
        .unwrap();
    let mine = chat
        .create_recipe(ada, recipe(TaskSpace::Personal, "Mine", 1.0))
        .await
        .unwrap();
    let meal = |space, plan, day: &str, slot: &str, recipe, servings| CreateMeal {
        key: Uuid::new_v4(),
        space,
        fields: MealFields {
            plan,
            day: day.into(),
            slot: slot.into(),
            recipe,
            servings,
            leftover_of: None,
        },
    };

    // A household plan only holds that household's recipes, in real slots and days.
    assert!(matches!(
        chat.create_meal(
            ada,
            meal(space, week.id, "2026-12-07", "midday", mine.id, 2)
        )
        .await,
        Err(ServiceError::Store(StoreError::InvalidMeal))
    ));
    for (day, slot, servings) in [
        ("2026-12-32", "midday", 2),
        ("12/07/2026", "midday", 2),
        ("2026-12-07", "snack", 2),
        ("2026-12-07", "midday", 0),
        ("2026-12-07", "midday", 1001),
    ] {
        assert!(
            chat.create_meal(ada, meal(space, week.id, day, slot, soup.id, servings))
                .await
                .is_err(),
            "{day} {slot} {servings}"
        );
    }
    let monday = chat
        .create_meal(
            ada,
            meal(space, week.id, "2026-12-07", "midday", soup.id, 4),
        )
        .await
        .unwrap();
    let tuesday = chat
        .create_meal(bo, meal(space, week.id, "2026-12-08", "midday", soup.id, 2))
        .await
        .unwrap();
    let sunday = chat
        .create_meal(
            ada,
            meal(space, week.id, "2026-12-13", "breakfast", bread.id, 2),
        )
        .await
        .unwrap();
    assert_eq!(chat.meals(bo, 0).await.unwrap().meals.len(), 3);
    assert!(chat.meals(ev, 0).await.unwrap().meals.is_empty());
    // Swapping the recipe of a meal works; the plan cannot change.
    let swapped = chat
        .update_meal(
            bo,
            sunday.id,
            MealFields {
                recipe: soup.id,
                ..sunday.fields.clone()
            },
        )
        .await
        .unwrap();
    assert_eq!(swapped.fields.recipe, soup.id);
    assert!(
        chat.update_meal(
            bo,
            sunday.id,
            MealFields {
                recipe: bread.id,
                plan: week.id + 100,
                ..sunday.fields.clone()
            }
        )
        .await
        .is_err()
    );

    // A range goes on a list scaled to servings and merged; an empty range cannot be added.
    let list = chat
        .create_shopping_list(
            ada,
            CreateShoppingList {
                key: Uuid::new_v4(),
                space,
                name: "Plan list".into(),
            },
        )
        .await
        .unwrap();
    let range = |from: &str, to: &str| AddPlanToList {
        list: list.id,
        from: from.into(),
        to: to.into(),
        language: None,
    };
    assert!(matches!(
        chat.add_plan_to_list(ada, week.id, range("2026-12-20", "2026-12-21"))
            .await,
        Err(ServiceError::Store(StoreError::EmptyRange))
    ));
    assert!(matches!(
        chat.add_plan_to_list(ada, week.id, range("2026-12-09", "2026-12-07"))
            .await,
        Err(ServiceError::InvalidMealRange)
    ));
    assert!(matches!(
        chat.add_plan_to_list(ev, week.id, range("2026-12-07", "2026-12-08"))
            .await,
        Err(ServiceError::Store(StoreError::NoSuchShopping))
    ));
    // Monday 4 servings of a 2-serving recipe is 200 g, Tuesday 2 servings is 100 g.
    let report = chat
        .add_plan_to_list(ada, week.id, range("2026-12-07", "2026-12-08"))
        .await
        .unwrap();
    assert_eq!((report.added, report.merged), (1, 1));
    let items = chat.shopping_items(ada, 0).await.unwrap().items;
    let flour: Vec<_> = items
        .iter()
        .filter(|i| i.fields.list == list.id && !i.deleted)
        .collect();
    assert_eq!(flour.len(), 1);
    assert_eq!(flour[0].fields.amount, Some(300.0));

    // Meal prep: leftovers point at an earlier cooking meal of the same recipe.
    let leftover = |day: &str, slot: &str, servings, of| {
        let mut c = meal(space, week.id, day, slot, soup.id, servings);
        c.fields.leftover_of = Some(of);
        c
    };
    let prep_error =
        |r: Result<_, ServiceError>| matches!(r, Err(ServiceError::Store(StoreError::MealPrep)));
    // Before the cooking meal, on another recipe, or on a leftover is refused.
    assert!(prep_error(
        chat.create_meal(ada, leftover("2026-12-12", "midday", 1, sunday.id))
            .await
            .map(|_| ())
    ));
    let mut other = leftover("2026-12-14", "midday", 1, sunday.id);
    other.fields.recipe = bread.id;
    assert!(prep_error(chat.create_meal(ada, other).await.map(|_| ())));
    let one = chat
        .create_meal(ada, leftover("2026-12-14", "midday", 1, sunday.id))
        .await
        .unwrap();
    let two = chat
        .create_meal(ada, leftover("2026-12-14", "afternoon", 2, sunday.id))
        .await
        .unwrap();
    assert!(prep_error(
        chat.create_meal(ada, leftover("2026-12-15", "midday", 1, one.id))
            .await
            .map(|_| ())
    ));
    // A cooking meal with leftovers keeps its recipe and stays before them.
    assert!(prep_error(
        chat.update_meal(
            ada,
            sunday.id,
            MealFields {
                recipe: bread.id,
                ..sunday.fields.clone()
            }
        )
        .await
        .map(|_| ())
    ));
    assert!(prep_error(
        chat.update_meal(
            ada,
            sunday.id,
            MealFields {
                day: "2026-12-14".into(),
                slot: "afternoon".into(),
                recipe: soup.id,
                ..sunday.fields.clone()
            }
        )
        .await
        .map(|_| ())
    ));
    // The list buys the whole batch once: 2 cooked plus 1 and 2 leftover servings.
    let prep_list = chat
        .create_shopping_list(
            ada,
            CreateShoppingList {
                key: Uuid::new_v4(),
                space,
                name: "Prep list".into(),
            },
        )
        .await
        .unwrap();
    let report = chat
        .add_plan_to_list(
            ada,
            week.id,
            AddPlanToList {
                list: prep_list.id,
                from: "2026-12-13".into(),
                to: "2026-12-14".into(),
                language: None,
            },
        )
        .await
        .unwrap();
    assert_eq!((report.added, report.merged), (1, 0));
    let items = chat.shopping_items(ada, 0).await.unwrap().items;
    let prepped: Vec<_> = items
        .iter()
        .filter(|i| i.fields.list == prep_list.id && !i.deleted)
        .collect();
    assert_eq!(prepped.len(), 1);
    assert_eq!(prepped[0].fields.amount, Some(250.0));
    // Deleting the cooking meal turns its leftovers into normal meals.
    chat.delete_meal(ada, sunday.id).await.unwrap();
    let after = chat.meals(ada, 0).await.unwrap().meals;
    for id in [one.id, two.id] {
        let m = after.iter().find(|m| m.id == id).unwrap();
        assert!(!m.deleted && m.fields.leftover_of.is_none());
    }

    // Deleting a recipe empties its slots; deleting a plan removes its meals.
    chat.delete_recipe(ada, soup.id).await.unwrap();
    let after = chat.meals(bo, 0).await.unwrap().meals;
    for id in [monday.id, tuesday.id, sunday.id] {
        let found = after.iter().find(|m| m.id == id).unwrap();
        assert!(found.deleted && found.fields.day.is_empty());
    }
    let kept = chat
        .create_meal(
            ada,
            meal(space, week.id, "2026-12-09", "afternoon", bread.id, 2),
        )
        .await
        .unwrap();
    chat.delete_meal_plan(bo, week.id).await.unwrap();
    let after = chat.meals(ada, 0).await.unwrap().meals;
    assert!(after.iter().find(|m| m.id == kept.id).unwrap().deleted);
    assert!(matches!(
        chat.create_meal(
            ada,
            meal(space, week.id, "2026-12-09", "midday", bread.id, 2)
        )
        .await,
        Err(ServiceError::Store(StoreError::InvalidMeal))
    ));
}

async fn money(chat: &HouseholdService, ada: &str) {
    let join = async |name: &str| {
        let email = format!("money-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let (bob, eve) = (join("bob").await, join("eve").await);
    let (bo, ev) = (bob.token.as_str(), eve.token.as_str());
    let home = chat.create_household(ada, "Purse Lane").await.unwrap();
    let invite = chat
        .create_household_invite(ada, home.id, None)
        .await
        .unwrap();
    chat.accept_household_invite(bo, &invite.token)
        .await
        .unwrap();
    let space = TaskSpace::Household(home.id);
    let category = |space, name: &str| CreateExpenseCategory {
        key: Uuid::new_v4(),
        space,
        name: name.into(),
    };
    let expense = |space, amount, day: &str, category| CreateExpense {
        key: Uuid::new_v4(),
        space,
        fields: ExpenseFields {
            amount,
            day: day.into(),
            category,
            note: " bread ".into(),
            payer: None,
            split: None,
        },
    };

    // Categories are tidied, made once per key, and seen only by whoever may.
    let key = Uuid::new_v4();
    let groceries = chat
        .create_expense_category(
            ada,
            CreateExpenseCategory {
                key,
                space,
                name: "  Food   shop ".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(groceries.name, "Food shop");
    let again = chat
        .create_expense_category(
            ada,
            CreateExpenseCategory {
                key,
                space,
                name: "Other".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(again.id, groceries.id);
    assert!(
        chat.create_expense_category(ada, category(space, "  "))
            .await
            .is_err()
    );
    let mine = chat
        .create_expense_category(ada, category(TaskSpace::Personal, "Mine"))
        .await
        .unwrap();
    assert_eq!(
        chat.expense_categories(bo, 0)
            .await
            .unwrap()
            .categories
            .len(),
        1
    );
    assert!(
        chat.expense_categories(ev, 0)
            .await
            .unwrap()
            .categories
            .is_empty()
    );
    assert!(matches!(
        chat.rename_expense_category(ev, groceries.id, "x".into())
            .await,
        Err(ServiceError::Store(StoreError::NoSuchMoney))
    ));
    assert_eq!(
        chat.rename_expense_category(bo, groceries.id, "Groceries".into())
            .await
            .unwrap()
            .name,
        "Groceries"
    );

    // Expenses are whole cents and need a real day; a category must be of the same space.
    for (amount, day) in [(0, "2026-12-07"), (-5, "2026-12-07"), (1_250, "2026-02-30")] {
        assert!(
            chat.create_expense(ada, expense(space, amount, day, None))
                .await
                .is_err(),
            "{amount} {day}"
        );
    }
    assert!(matches!(
        chat.create_expense(ada, expense(space, 100, "2026-12-07", Some(mine.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    let bread = chat
        .create_expense(ada, expense(space, 1_250, "2026-12-07", Some(groceries.id)))
        .await
        .unwrap();
    assert_eq!(bread.fields.note, "bread");
    let dime = chat
        .create_expense(bo, expense(space, 10, "2026-12-08", Some(groceries.id)))
        .await
        .unwrap();
    assert_eq!(chat.expenses(bo, 0).await.unwrap().expenses.len(), 2);
    assert!(chat.expenses(ev, 0).await.unwrap().expenses.is_empty());
    assert!(matches!(
        chat.delete_expense(ev, bread.id).await,
        Err(ServiceError::Store(StoreError::NoSuchMoney))
    ));
    let edited = chat
        .update_expense(
            bo,
            bread.id,
            ExpenseFields {
                amount: 1_300,
                ..bread.fields.clone()
            },
        )
        .await
        .unwrap();
    assert_eq!(edited.fields.amount, 1_300);

    // Deleting a category keeps its expenses, without a category.
    chat.delete_expense_category(ada, groceries.id)
        .await
        .unwrap();
    let after = chat.expenses(ada, 0).await.unwrap().expenses;
    for id in [bread.id, dime.id] {
        let found = after.iter().find(|e| e.id == id).unwrap();
        assert!(!found.deleted && found.fields.category.is_none());
    }
    assert!(matches!(
        chat.create_expense(ada, expense(space, 100, "2026-12-07", Some(groceries.id)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    chat.delete_expense(ada, dime.id).await.unwrap();
    let after = chat.expenses(ada, 0).await.unwrap().expenses;
    let gone = after.iter().find(|e| e.id == dime.id).unwrap();
    assert!(gone.deleted && gone.fields.amount == 0 && gone.fields.day.is_empty());

    // Payer and split: members only, percentages add to 100, nothing in a personal space.
    let details = chat.household(ada, home.id).await.unwrap();
    let ada_id = details
        .members
        .iter()
        .find(|m| m.id != bob.user.id)
        .unwrap()
        .id
        .0;
    let bob_id = bob.user.id.0;
    let eve_id = eve.user.id.0;
    let shared = |payer, split| {
        let mut e = expense(space, 3_001, "2026-12-09", None);
        e.fields.payer = payer;
        e.fields.split = split;
        e
    };
    let percent = |shares: &[(u64, u32)]| {
        Some(Split::Percent {
            shares: shares
                .iter()
                .map(|&(user, bp)| Share { user, bp })
                .collect(),
        })
    };
    for bad in [
        percent(&[(ada_id, 6_000), (bob_id, 3_000)]),
        percent(&[(ada_id, 6_000), (bob_id, 5_000)]),
        percent(&[(ada_id, 5_000), (ada_id, 5_000)]),
        percent(&[]),
        percent(&[(ada_id, 10_000), (bob_id, 0)]),
    ] {
        assert!(matches!(
            chat.create_expense(ada, shared(Some(ada_id), bad)).await,
            Err(ServiceError::InvalidSplit)
        ));
    }
    // A non-member cannot pay or take part.
    assert!(matches!(
        chat.create_expense(ada, shared(Some(eve_id), Some(Split::Equal)))
            .await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    assert!(matches!(
        chat.create_expense(
            ada,
            shared(Some(ada_id), percent(&[(ada_id, 5_000), (eve_id, 5_000)]))
        )
        .await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    let mut personal = expense(TaskSpace::Personal, 100, "2026-12-09", None);
    personal.fields.split = Some(Split::Equal);
    assert!(matches!(
        chat.create_expense(ada, personal).await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    let by_bob = chat
        .create_expense(
            bo,
            shared(Some(bob_id), percent(&[(ada_id, 3_333), (bob_id, 6_667)])),
        )
        .await
        .unwrap();
    assert_eq!(by_bob.fields.payer, Some(bob_id));
    // A split without a payer was paid by whoever made it; the payer can change.
    let by_ada = chat
        .create_expense(ada, shared(None, Some(Split::Others)))
        .await
        .unwrap();
    assert_eq!(by_ada.fields.payer, Some(ada_id));
    let moved = chat
        .update_expense(
            ada,
            by_ada.id,
            ExpenseFields {
                payer: Some(bob_id),
                split: Some(Split::Alone),
                ..by_ada.fields.clone()
            },
        )
        .await
        .unwrap();
    assert_eq!(moved.fields.payer, Some(bob_id));
    assert_eq!(moved.fields.split, Some(Split::Alone));
    assert!(
        chat.update_expense(
            ada,
            by_ada.id,
            ExpenseFields {
                payer: Some(eve_id),
                ..by_ada.fields.clone()
            }
        )
        .await
        .is_err()
    );

    // Budgets: a monthly limit in total or per category, one of each, seen by the space.
    let budget = |space, category, amount| CreateBudget {
        key: Uuid::new_v4(),
        space,
        fields: BudgetFields { category, amount },
    };
    let fun = chat
        .create_expense_category(ada, category(space, "Fun"))
        .await
        .unwrap();
    for bad in [0, -1, 100_000_000_001] {
        assert!(
            chat.create_budget(ada, budget(space, None, bad))
                .await
                .is_err()
        );
    }
    assert!(matches!(
        chat.create_budget(ada, budget(space, Some(mine.id), 5_000))
            .await,
        Err(ServiceError::Store(StoreError::InvalidExpense))
    ));
    let total = chat
        .create_budget(ada, budget(space, None, 80_000))
        .await
        .unwrap();
    let on_fun = chat
        .create_budget(bo, budget(space, Some(fun.id), 5_000))
        .await
        .unwrap();
    // A second budget for the same thing changes the first.
    let again = chat
        .create_budget(bo, budget(space, Some(fun.id), 6_000))
        .await
        .unwrap();
    assert_eq!((again.id, again.fields.amount), (on_fun.id, 6_000));
    let live =
        |all: Vec<app::protocol::money::Budget>| all.into_iter().filter(|b| !b.deleted).count();
    assert_eq!(live(chat.budgets(ada, 0).await.unwrap().budgets), 2);
    assert!(chat.budgets(ev, 0).await.unwrap().budgets.is_empty());
    let own = chat
        .create_budget(ada, budget(TaskSpace::Personal, None, 1_000))
        .await
        .unwrap();
    assert_ne!(own.id, total.id);
    assert!(matches!(
        chat.update_budget(ev, total.id, 1).await,
        Err(ServiceError::Store(StoreError::NoSuchMoney))
    ));
    assert_eq!(
        chat.update_budget(bo, total.id, 90_000)
            .await
            .unwrap()
            .fields
            .amount,
        90_000
    );
    assert!(chat.update_budget(bo, total.id, 0).await.is_err());
    // Deleting a category removes its budget; deleting a budget keeps the category.
    chat.delete_expense_category(ada, fun.id).await.unwrap();
    let after = chat.budgets(ada, 0).await.unwrap().budgets;
    let gone = after.iter().find(|b| b.id == on_fun.id).unwrap();
    assert!(gone.deleted && gone.fields.amount == 0);
    chat.delete_budget(ada, total.id).await.unwrap();
    assert_eq!(live(chat.budgets(bo, 0).await.unwrap().budgets), 0);
    let fresh = chat
        .create_budget(ada, budget(space, None, 70_000))
        .await
        .unwrap();
    assert_ne!(fresh.id, total.id);

    // Bills: paying makes the expense and moves the due day, once per key.
    let bill = |space, due: &str, repeat| CreateBill {
        key: Uuid::new_v4(),
        space,
        fields: BillFields {
            name: " Rent ".into(),
            amount: 80_000,
            due: due.into(),
            repeat,
            category: None,
        },
    };
    assert!(
        chat.create_bill(ada, bill(space, "2026-02-30", Repeat::Monthly))
            .await
            .is_err()
    );
    let rent = chat
        .create_bill(ada, bill(space, "2026-01-31", Repeat::Monthly))
        .await
        .unwrap();
    assert_eq!(rent.fields.name, "Rent");
    assert!(chat.bills(ev, 0).await.unwrap().bills.is_empty());
    let pay = |day: &str| PayBill {
        key: Uuid::new_v4(),
        day: day.into(),
        payer: Some(bob_id),
        split: Some(Split::Equal),
    };
    let first = pay("2026-01-30");
    let paid = chat.pay_bill(bo, rent.id, first.clone()).await.unwrap();
    assert_eq!(paid.bill.fields.due, "2026-02-28");
    assert_eq!(paid.expense.fields.amount, 80_000);
    assert_eq!(paid.expense.fields.note, "Rent");
    assert_eq!(paid.bill.last_payer, Some(bob_id));
    // The same key again: the same expense, nothing moves.
    let retry = chat.pay_bill(bo, rent.id, first).await.unwrap();
    assert_eq!(retry.expense.id, paid.expense.id);
    assert_eq!(retry.bill.fields.due, "2026-02-28");
    let before = chat.expenses(ada, 0).await.unwrap().expenses.len();
    let second = chat
        .pay_bill(ada, rent.id, pay("2026-02-28"))
        .await
        .unwrap();
    assert_eq!(second.bill.fields.due, "2026-03-31");
    assert_eq!(
        chat.expenses(ada, 0).await.unwrap().expenses.len(),
        before + 1
    );
    // A device that made the expense itself first leaves one expense.
    let key = Uuid::new_v4();
    let local = chat
        .create_expense(
            ada,
            CreateExpense {
                key,
                ..expense(space, 80_000, "2026-03-31", None)
            },
        )
        .await
        .unwrap();
    let joined = chat
        .pay_bill(
            ada,
            rent.id,
            PayBill {
                key,
                day: "2026-03-31".into(),
                payer: None,
                split: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(joined.expense.id, local.id);
    assert_eq!(joined.bill.fields.due, "2026-04-30");
    // A bill that does not repeat is gone once paid; a non-member cannot pay for it.
    let once = chat
        .create_bill(ada, bill(space, "2026-05-01", Repeat::Once))
        .await
        .unwrap();
    assert!(matches!(
        chat.pay_bill(ev, once.id, pay("2026-05-01")).await,
        Err(ServiceError::Store(StoreError::NoSuchMoney))
    ));
    let done = chat
        .pay_bill(ada, once.id, pay("2026-05-01"))
        .await
        .unwrap();
    assert!(done.bill.deleted);
    let list = chat.bills(ada, 0).await.unwrap().bills;
    assert!(list.iter().find(|b| b.id == once.id).unwrap().deleted);
    assert!(!list.iter().find(|b| b.id == rent.id).unwrap().deleted);
    let changed = chat
        .update_bill(
            ada,
            rent.id,
            BillFields {
                amount: 85_000,
                ..rent.fields.clone()
            },
        )
        .await
        .unwrap();
    assert_eq!(changed.fields.amount, 85_000);
    chat.delete_bill(ada, rent.id).await.unwrap();

    // Savings goals: deposits and withdrawals, never below nothing.
    let goal = chat
        .create_saving_goal(
            ada,
            CreateSavingGoal {
                key: Uuid::new_v4(),
                space,
                fields: SavingGoalFields {
                    name: "Holiday".into(),
                    target: 120_000,
                    date: Some("2027-06-01".into()),
                },
            },
        )
        .await
        .unwrap();
    let entry = |goal, amount, day: &str| CreateSavingEntry {
        key: Uuid::new_v4(),
        space,
        fields: SavingEntryFields {
            goal,
            amount,
            day: day.into(),
            note: String::new(),
        },
    };
    assert!(
        chat.create_saving_entry(ada, entry(goal.id, 0, "2026-12-01"))
            .await
            .is_err()
    );
    assert!(matches!(
        chat.create_saving_entry(ada, entry(goal.id, -1, "2026-12-01"))
            .await,
        Err(ServiceError::Store(StoreError::InvalidSaving))
    ));
    assert!(matches!(
        chat.create_saving_entry(ada, entry(goal.id + 999, 1, "2026-12-01"))
            .await,
        Err(ServiceError::Store(StoreError::InvalidSaving))
    ));
    let deposit = chat
        .create_saving_entry(bo, entry(goal.id, 50_000, "2026-12-01"))
        .await
        .unwrap();
    chat.create_saving_entry(ada, entry(goal.id, -20_000, "2026-12-02"))
        .await
        .unwrap();
    assert!(matches!(
        chat.create_saving_entry(ada, entry(goal.id, -30_001, "2026-12-03"))
            .await,
        Err(ServiceError::Store(StoreError::InvalidSaving))
    ));
    assert!(matches!(
        chat.delete_saving_entry(ada, deposit.id).await,
        Err(ServiceError::Store(StoreError::InvalidSaving))
    ));
    assert_eq!(chat.saving_entries(bo, 0).await.unwrap().entries.len(), 2);
    assert!(chat.saving_entries(ev, 0).await.unwrap().entries.is_empty());
    assert!(chat.saving_goals(ev, 0).await.unwrap().goals.is_empty());
    chat.delete_saving_goal(bo, goal.id).await.unwrap();
    assert!(
        chat.saving_entries(ada, 0)
            .await
            .unwrap()
            .entries
            .iter()
            .all(|e| e.deleted)
    );

    // Receipts: items, a photo and a category of the same space; converted only when they add up.
    let item = |name: &str, amount, category| ReceiptItem {
        name: name.into(),
        amount,
        category,
    };
    let receipt = |space, items: Vec<ReceiptItem>, total, photo| CreateReceipt {
        key: Uuid::new_v4(),
        space,
        fields: ReceiptFields {
            shop: " Corner  shop ".into(),
            day: "2026-12-10".into(),
            total,
            items,
            photo,
            converted: false,
            read: None,
        },
    };
    let photo = chat
        .upload_document(
            ada,
            app::protocol::document::UploadQuery {
                name: "receipt.jpg".into(),
                household: Some(home.id),
                folder: None,
            },
            "image/jpeg",
            b"jpeg",
        )
        .await
        .unwrap();
    let own_photo = chat
        .upload_document(
            ada,
            app::protocol::document::UploadQuery {
                name: "mine.jpg".into(),
                household: None,
                folder: None,
            },
            "image/jpeg",
            b"jpeg",
        )
        .await
        .unwrap();
    let food = chat
        .create_expense_category(ada, category(space, "Food"))
        .await
        .unwrap();
    for bad in [
        receipt(space, vec![], 0, None),
        receipt(space, vec![item("", 100, None)], 100, None),
        receipt(space, vec![item("Milk", 0, None)], 100, None),
        receipt(space, vec![item("Milk", 100, Some(mine.id))], 100, None),
        receipt(space, vec![], 100, Some(own_photo.id)),
    ] {
        assert!(chat.create_receipt(ada, bad).await.is_err());
    }
    let typed = chat
        .create_receipt(
            ada,
            receipt(
                space,
                vec![
                    item("Milk", 250, Some(food.id)),
                    item("Soap", 400, None),
                    item("Coupon", -100, None),
                ],
                550,
                Some(photo.id),
            ),
        )
        .await
        .unwrap();
    assert_eq!(typed.fields.shop, "Corner shop");
    assert_eq!(typed.fields.item_sum(), 550);
    assert_eq!(chat.receipts(bo, 0).await.unwrap().receipts.len(), 1);
    assert!(chat.receipts(ev, 0).await.unwrap().receipts.is_empty());
    // Items that do not add up cannot be converted; ones that do can, and then nothing changes.
    let lopsided = ReceiptFields {
        total: 600,
        converted: true,
        ..typed.fields.clone()
    };
    assert!(matches!(
        chat.update_receipt(ada, typed.id, lopsided).await,
        Err(ServiceError::InvalidReceipt)
    ));
    let done = chat
        .update_receipt(
            bo,
            typed.id,
            ReceiptFields {
                converted: true,
                ..typed.fields.clone()
            },
        )
        .await
        .unwrap();
    assert!(done.fields.converted);
    assert!(matches!(
        chat.update_receipt(
            ada,
            typed.id,
            ReceiptFields {
                shop: "Other".into(),
                ..done.fields.clone()
            }
        )
        .await,
        Err(ServiceError::Store(StoreError::InvalidReceipt))
    ));
    // A receipt without items converts with its total alone.
    let bare = chat
        .create_receipt(ada, receipt(space, vec![], 1_999, None))
        .await
        .unwrap();
    assert!(
        chat.update_receipt(
            ada,
            bare.id,
            ReceiptFields {
                converted: true,
                ..bare.fields.clone()
            }
        )
        .await
        .is_ok()
    );
    assert!(matches!(
        chat.delete_receipt(ev, bare.id).await,
        Err(ServiceError::Store(StoreError::NoSuchMoney))
    ));
    chat.delete_receipt(ada, bare.id).await.unwrap();
    // Deleting a category does not touch a receipt's items; a deleted photo clears the link.
    assert!(
        chat.receipts(ada, 0)
            .await
            .unwrap()
            .receipts
            .iter()
            .any(|r| r.id == bare.id && r.deleted)
    );

    // One currency per space: the euro until one is set, only the offered ones.
    assert_eq!(chat.currency(ada, space).await.unwrap().currency, "EUR");
    let set = |space, currency: &str| SetCurrency {
        space,
        currency: currency.into(),
    };
    assert!(chat.set_currency(ada, set(space, "XYZ")).await.is_err());
    chat.set_currency(bo, set(space, "USD")).await.unwrap();
    assert_eq!(chat.currency(ada, space).await.unwrap().currency, "USD");
    assert_eq!(
        chat.currency(ada, TaskSpace::Personal)
            .await
            .unwrap()
            .currency,
        "EUR"
    );
    chat.set_currency(ada, set(space, "GBP")).await.unwrap();
    assert_eq!(chat.currency(bo, space).await.unwrap().currency, "GBP");
    assert!(chat.currency(ev, space).await.is_err());
    assert!(chat.set_currency(ev, set(space, "USD")).await.is_err());
}

#[laravel::test]
async fn quests_chests_and_creatures(app: Application) {
    use app::protocol::quest::{QuestKind, Rarity};
    use app::quests::CATALOG;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let join = async |name: &str| {
        let email = format!("quest-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let ada = join("ada").await;
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = join("bob").await;
    let (ad, bo) = (ada.token.as_str(), bob.token.as_str());
    let ada_user = chat.authenticate(ad).await.unwrap().id;
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
        .to_string();

    // A person has three different quests for today, the same on every read,
    // and starts with no chest and no creature.
    let first = chat.quests(ad).await.unwrap();
    assert_eq!(first.day, today);
    assert_eq!(first.quests.len(), 3);
    assert!(
        first
            .quests
            .iter()
            .all(|q| q.progress == 0 && q.chest_id.is_none())
    );
    assert_eq!(chat.quests(ad).await.unwrap(), first);
    let kinds: std::collections::HashSet<_> = first.quests.iter().map(|q| &q.kind).collect();
    assert_eq!(kinds.len(), 3);
    assert!(chat.chests(ad).await.unwrap().chests.is_empty());
    let dex = chat.creatures(ad).await.unwrap().creatures;
    assert_eq!(dex.len(), CATALOG.creatures.len());
    assert!(dex.iter().all(|c| c.count == 0 && c.first_at_ms.is_none()));

    // One quest of every kind, to see that each real action counts. Task
    // quests want two, to see that one task counts once.
    let all = [
        QuestKind::TaskDone,
        QuestKind::ShoppingAdded,
        QuestKind::ExpenseLogged,
        QuestKind::RecipeSaved,
        QuestKind::MealPlanned,
        QuestKind::NoteWritten,
        QuestKind::BillPaid,
        QuestKind::SavingDeposited,
    ];
    let mine: Vec<_> = all
        .iter()
        .map(|kind| app::repositories::NewQuest {
            key: kind.as_str(),
            kind: *kind,
            goal: if *kind == QuestKind::TaskDone { 2 } else { 1 },
            chest: "wooden",
        })
        .collect();
    store.ensure_quests(ada_user, &today, &mine).await.unwrap();
    let progress = async |token: &str, kind: QuestKind| {
        let quests = chat.quests(token).await.unwrap().quests;
        let found = quests.into_iter().find(|q| q.key == kind.as_str());
        found.map(|q| (q.progress, q.chest_id.is_some()))
    };

    // A task counts once however often it is ticked.
    let one = chat
        .create_task(ad, new_task(TaskSpace::Personal, "One"))
        .await
        .unwrap();
    assert_eq!(progress(ad, QuestKind::TaskDone).await, Some((0, false)));
    for done in [true, false, true] {
        chat.set_task_done(ad, one.id, done).await.unwrap();
    }
    assert_eq!(progress(ad, QuestKind::TaskDone).await, Some((1, false)));
    let two = chat
        .create_task(ad, new_task(TaskSpace::Personal, "Two"))
        .await
        .unwrap();
    chat.set_task_done(ad, two.id, true).await.unwrap();
    assert_eq!(progress(ad, QuestKind::TaskDone).await, Some((2, true)));
    // Going past the goal changes nothing: one quest, one chest.
    let three = chat
        .create_task(ad, new_task(TaskSpace::Personal, "Three"))
        .await
        .unwrap();
    chat.set_task_done(ad, three.id, true).await.unwrap();
    assert_eq!(progress(ad, QuestKind::TaskDone).await, Some((2, true)));
    // Someone else's work is not mine.
    assert_eq!(progress(bo, QuestKind::TaskDone).await, None);

    // Every other kind, through the action that counts. Sending a create
    // again with its key must not count twice.
    let note = new_note(TaskSpace::Personal, Some("Idea"), None);
    chat.create_note(ad, note.clone()).await.unwrap();
    chat.create_note(ad, note).await.unwrap();
    let expense = CreateExpense {
        key: Uuid::new_v4(),
        space: TaskSpace::Personal,
        fields: ExpenseFields {
            amount: 500,
            day: today.clone(),
            category: None,
            note: "Milk".into(),
            payer: None,
            split: None,
        },
    };
    chat.create_expense(ad, expense.clone()).await.unwrap();
    chat.create_expense(ad, expense).await.unwrap();
    let list = chat
        .create_shopping_list(
            ad,
            CreateShoppingList {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                name: "Weekly".into(),
            },
        )
        .await
        .unwrap();
    chat.create_shopping_item(
        ad,
        CreateShoppingItem {
            key: Uuid::new_v4(),
            space: TaskSpace::Personal,
            fields: ShoppingFields {
                list: list.id,
                name: "Salt".into(),
                ..ShoppingFields::default()
            },
        },
    )
    .await
    .unwrap();
    let recipe = chat
        .create_recipe(
            ad,
            CreateRecipe {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: RecipeFields {
                    title: "Soup".into(),
                    ..RecipeFields::default()
                },
            },
        )
        .await
        .unwrap();
    let plan = chat
        .create_meal_plan(
            ad,
            CreateMealPlan {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                name: "Week".into(),
            },
        )
        .await
        .unwrap();
    chat.create_meal(
        ad,
        CreateMeal {
            key: Uuid::new_v4(),
            space: TaskSpace::Personal,
            fields: MealFields {
                plan: plan.id,
                day: today.clone(),
                slot: "midday".into(),
                recipe: recipe.id,
                servings: 2,
                leftover_of: None,
            },
        },
    )
    .await
    .unwrap();
    let bill = chat
        .create_bill(
            ad,
            CreateBill {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: BillFields {
                    name: "Rent".into(),
                    amount: 80_000,
                    due: today.clone(),
                    repeat: Repeat::Monthly,
                    category: None,
                },
            },
        )
        .await
        .unwrap();
    let pay = PayBill {
        key: Uuid::new_v4(),
        day: today.clone(),
        payer: None,
        split: None,
    };
    chat.pay_bill(ad, bill.id, pay.clone()).await.unwrap();
    chat.pay_bill(ad, bill.id, pay).await.unwrap();
    let goal = chat
        .create_saving_goal(
            ad,
            CreateSavingGoal {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: SavingGoalFields {
                    name: "Trip".into(),
                    target: 100_000,
                    date: None,
                },
            },
        )
        .await
        .unwrap();
    let deposit = |amount| CreateSavingEntry {
        key: Uuid::new_v4(),
        space: TaskSpace::Personal,
        fields: SavingEntryFields {
            goal: goal.id,
            amount,
            day: today.clone(),
            note: String::new(),
        },
    };
    // A withdrawal is no deposit.
    chat.create_saving_entry(ad, deposit(1000)).await.unwrap();
    chat.create_saving_entry(ad, deposit(-200)).await.unwrap();
    for kind in &all[1..] {
        assert_eq!(
            progress(ad, *kind).await,
            Some((1, true)),
            "{}",
            kind.as_str()
        );
    }

    // Each completed quest gave one chest, and the quests of other days are separate.
    let waiting = chat.chests(ad).await.unwrap().chests;
    // The three quests the server picked count the same actions, so there may be more.
    let total = waiting.len();
    assert!(total >= all.len());
    assert!(waiting.iter().all(|c| c.season.is_none()));
    store
        .ensure_quests(ada_user, "2000-01-01", &mine[..1])
        .await
        .unwrap();
    let old = store.quests_on(ada_user, "2000-01-01").await.unwrap();
    assert_eq!((old.quests.len(), old.quests[0].progress), (1, 0));

    // Opening gives a creature of the catalog, from the server's roll, and
    // opening again shows the same one without adding it twice.
    let id = waiting[0].id;
    let opened = chat.open_chest(ad, id).await.unwrap();
    let def = CATALOG.creature(&opened.species).unwrap();
    assert_eq!(
        (opened.rarity, opened.chest_key.as_str()),
        (def.rarity, "wooden")
    );
    assert_eq!((opened.is_new, opened.count, opened.chest), (true, 1, id));
    assert_eq!(chat.open_chest(ad, id).await.unwrap(), opened);
    assert_eq!(chat.chests(ad).await.unwrap().chests.len(), total - 1);
    let owned =
        |dex: Vec<app::protocol::quest::Creature>| -> u32 { dex.iter().map(|c| c.count).sum() };
    assert_eq!(owned(chat.creatures(ad).await.unwrap().creatures), 1);

    // Nobody opens another person's chest, and nothing else exists to open.
    for (token, chest) in [(bo, id), (bo, waiting[1].id), (ad, 999_999)] {
        assert!(matches!(
            chat.open_chest(token, chest).await,
            Err(ServiceError::Store(StoreError::NoSuchChest))
        ));
    }
    assert_eq!(
        ServiceError::Store(StoreError::NoSuchChest).code(),
        ErrorCode::NotFound
    );

    // The rest: every chest adds one to the collection, and a species found
    // twice is new only the first time.
    let mut news = 1;
    for chest in &waiting[1..] {
        news += u32::from(chat.open_chest(ad, chest.id).await.unwrap().is_new);
    }
    assert!(chat.chests(ad).await.unwrap().chests.is_empty());
    let dex = chat.creatures(ad).await.unwrap().creatures;
    assert_eq!(owned(dex.clone()), total as u32);
    assert_eq!(dex.iter().filter(|c| c.count > 0).count() as u32, news);
    assert!(
        dex.iter()
            .filter(|c| c.count > 0)
            .all(|c| c.first_at_ms.is_some())
    );
    assert!(dex.iter().any(|c| c.rarity == Rarity::Legendary));
    assert!(
        chat.creatures(bo)
            .await
            .unwrap()
            .creatures
            .iter()
            .all(|c| c.count == 0)
    );
}

#[laravel::test]
async fn creatures_level_up_and_the_companion_plays(app: Application) {
    use app::protocol::quest::{QuestKind, Rarity, SetCompanionRequest};
    use app::quests::{CATALOG, LEVEL_CAP};
    use app::repositories::NewQuest;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let join = async |name: &str| {
        let email = format!("level-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let ada = join("ada").await;
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = join("bob").await;
    let (ad, bo) = (ada.token.as_str(), bob.token.as_str());
    let me = chat.authenticate(ad).await.unwrap().id;
    let day = "2026-12-07";
    let species = async |token: &str, key: &str| {
        let dex = chat.creatures(token).await.unwrap().creatures;
        dex.into_iter().find(|c| c.species == key).unwrap()
    };
    let new_quest = |key: &'static str, kind, chest| NewQuest {
        key,
        kind,
        goal: 1,
        chest,
    };
    // Finishes a quest of `kind` with a thing of the given id.
    let finish = async |kind: QuestKind, reference: u64| {
        store
            .record_quest_event(me, day, kind, reference)
            .await
            .unwrap()
    };
    store
        .ensure_quests(
            me,
            day,
            &[
                new_quest("one", QuestKind::NoteWritten, "wooden"),
                new_quest("two", QuestKind::MealPlanned, "silver"),
                new_quest("three", QuestKind::BillPaid, "golden"),
                new_quest("four", QuestKind::ShoppingAdded, "wooden"),
            ],
        )
        .await
        .unwrap();

    // A creature owned before levels existed starts at level 1 with the stats
    // of its species, and everyone can see every species' level 1 stats.
    let kettlefox = CATALOG.creature("kettlefox").unwrap();
    let dex = chat.creatures(ad).await.unwrap().creatures;
    assert!(
        dex.iter()
            .all(|c| c.level == 1 && c.experience == 0 && !c.companion)
    );
    assert!(dex.iter().all(|c| c.next_level_experience == Some(20)));
    assert_eq!(species(ad, "kettlefox").await.element, "fire");
    assert_eq!(species(ad, "kettlefox").await.stats, kettlefox.base);

    // Without a companion, finishing a quest gives no experience to anyone.
    assert_eq!(finish(QuestKind::NoteWritten, 1).await, 1);
    let chests = chat.chests(ad).await.unwrap().chests;
    assert_eq!(chests.len(), 1);
    let first = store
        .open_chest(me, chests[0].id, "kettlefox", Rarity::Rare)
        .await
        .unwrap();
    // The first of a species gives no experience.
    assert_eq!(
        (
            first.is_new,
            first.experience_gained,
            first.level,
            first.leveled_up
        ),
        (true, 0, 1, false)
    );
    // The repository leaves the element to the service, which names it; the
    // chest was opened, so this shows the same creature again.
    let shown = chat.open_chest(ad, chests[0].id).await.unwrap();
    assert_eq!(
        (shown.species.as_str(), shown.element.as_str()),
        ("kettlefox", "fire")
    );

    // Only a species the person owns can be the companion, and only on the
    // person's own account.
    for (token, key) in [(ad, "mossling"), (bo, "kettlefox"), (ad, "no_such_species")] {
        let request = SetCompanionRequest {
            species: Some(key.into()),
        };
        assert!(matches!(
            chat.set_companion(token, request).await,
            Err(ServiceError::Store(StoreError::NoSuchCreature))
        ));
    }
    assert_eq!(
        ServiceError::Store(StoreError::NoSuchCreature).code(),
        ErrorCode::NotFound
    );
    let request = SetCompanionRequest {
        species: Some("kettlefox".into()),
    };
    let dex = chat.set_companion(ad, request).await.unwrap().creatures;
    assert_eq!(dex.iter().filter(|c| c.companion).count(), 1);
    assert!(species(ad, "kettlefox").await.companion);

    // A quest gives the companion experience once: 20 from a silver chest is
    // the whole of level 1.
    assert_eq!(finish(QuestKind::MealPlanned, 7).await, 1);
    assert_eq!(finish(QuestKind::MealPlanned, 7).await, 0);
    let c = species(ad, "kettlefox").await;
    assert_eq!(
        (c.level, c.experience, c.next_level_experience),
        (2, 0, Some(25))
    );
    assert_eq!(c.stats, kettlefox.stats_at(2));
    assert_eq!(
        c.stats.attack,
        kettlefox.base.attack + kettlefox.growth.attack
    );
    // 40 from a golden chest: 25 for level 2, and 15 towards level 3.
    assert_eq!(finish(QuestKind::BillPaid, 8).await, 1);
    let c = species(ad, "kettlefox").await;
    assert_eq!((c.level, c.experience), (3, 15));
    // Somebody else's play changes nothing here.
    assert!(species(bo, "kettlefox").await.level == 1);

    // A duplicate gives its species experience, once, even when the chest is
    // opened again. The wooden chest's quest gave the companion 10 (15 + 10 =
    // 25); a rare duplicate gives 20, and level 3 asks for 30.
    assert_eq!(finish(QuestKind::ShoppingAdded, 9).await, 1);
    let waiting = chat.chests(ad).await.unwrap().chests;
    let id = waiting.iter().map(|c| c.id).max().unwrap();
    assert_ne!(id, chests[0].id);
    let again = store
        .open_chest(me, id, "kettlefox", Rarity::Rare)
        .await
        .unwrap();
    assert_eq!(
        (
            again.is_new,
            again.count,
            again.experience_gained,
            again.level,
            again.leveled_up
        ),
        (false, 2, 20, 4, true)
    );
    let retry = store
        .open_chest(me, id, "mossling", Rarity::Common)
        .await
        .unwrap();
    assert_eq!(retry, again);
    let c = species(ad, "kettlefox").await;
    assert_eq!((c.count, c.level, c.experience), (2, 4, 15));

    // Taking the companion away stops the experience; the level stays.
    let none = SetCompanionRequest { species: None };
    chat.set_companion(ad, none).await.unwrap();
    assert!(!species(ad, "kettlefox").await.companion);

    // The level cap: a legendary duplicate gives 80, so about 33 of them reach
    // it, and after that nothing counts.
    let keys: Vec<&'static str> = (0..40)
        .map(|i| &*Box::leak(format!("cap{i}").into_boxed_str()))
        .collect();
    let many: Vec<NewQuest> = keys
        .iter()
        .map(|k| new_quest(k, QuestKind::SavingDeposited, "wooden"))
        .collect();
    store.ensure_quests(me, day, &many).await.unwrap();
    assert_eq!(finish(QuestKind::SavingDeposited, 1).await, 40);
    let waiting = chat.chests(ad).await.unwrap().chests;
    let mut last = None;
    let mut level_ups = 0;
    for chest in waiting.iter().filter(|c| c.id > id) {
        let o = store
            .open_chest(me, chest.id, "ember_wyrm", Rarity::Legendary)
            .await
            .unwrap();
        level_ups += u32::from(o.leveled_up);
        last = Some(o);
    }
    let last = last.unwrap();
    assert_eq!((last.level, last.experience_gained), (LEVEL_CAP, 0));
    assert!(!last.leveled_up && level_ups > 1);
    let c = species(ad, "ember_wyrm").await;
    assert_eq!(
        (c.level, c.experience, c.next_level_experience),
        (LEVEL_CAP, 0, None)
    );
    let wyrm = CATALOG.creature("ember_wyrm").unwrap();
    assert_eq!(c.stats, wyrm.stats_at(LEVEL_CAP));
    assert!(c.count >= 33);
}

#[laravel::test]
async fn avatars_wardrobe_and_the_clothing_chest(app: Application) {
    use app::protocol::avatar::{AvatarLook, AvatarResponse, SetWornRequest, Slot};
    use app::protocol::quest::{DropKind, QuestKind};
    use app::quests::CATALOG;
    use app::repositories::NewQuest;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let join = async |name: &str| {
        let email = format!("avatar-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let ada = join("ada").await;
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = join("bob").await;
    let (ad, bo) = (ada.token.as_str(), bob.token.as_str());
    let me = chat.authenticate(ad).await.unwrap().id;
    let day = "2026-12-07";
    let owned_keys = |a: &AvatarResponse| -> Vec<String> {
        a.items
            .iter()
            .filter(|i| i.owned)
            .map(|i| i.key.clone())
            .collect()
    };

    // A new person owns exactly the default items (plain T-shirt, jeans and
    // sneakers in every colour, every hair style), has no database rows for
    // them, and wears the starter outfit. Everything else is locked.
    let first = chat.avatar(ad).await.unwrap();
    let looks = CATALOG.looks;
    assert_eq!(
        (
            first.look.skin.as_str(),
            first.look.hair_color.as_str(),
            first.look.underwear_color.as_str()
        ),
        (
            looks.default_skin,
            looks.default_hair_color,
            looks.default_underwear_color
        )
    );
    assert_eq!(first.options.skin.len(), looks.skin.len());
    assert_eq!(first.options.hair_color.len(), looks.hair_color.len());
    assert_eq!(first.options.underwear_color.len(), 10);
    assert_eq!(
        first.options.underwear_color.len(),
        looks.underwear_color.len()
    );
    assert_eq!(first.items.len(), CATALOG.wardrobe.len());
    let mut owned = owned_keys(&first);
    owned.sort();
    let mut free: Vec<String> = CATALOG
        .wardrobe
        .iter()
        .filter(|e| {
            [
                "hair_",
                "top_plain_tshirt",
                "bottom_jeans",
                "shoes_sneakers",
            ]
            .iter()
            .any(|p| e.key.starts_with(p))
        })
        .map(|e| e.key.to_owned())
        .collect();
    free.sort();
    assert_eq!(owned, free);
    assert!(first.items.iter().all(|i| i.first_at_ms.is_none()));
    assert!(store.unlocked_items(me).await.unwrap().is_empty());
    let outfit: Vec<_> = first
        .worn
        .iter()
        .map(|w| (w.slot, w.item.as_str()))
        .collect();
    assert_eq!(
        outfit,
        [
            (Slot::Hair, "hair_short"),
            (Slot::Top, "top_plain_tshirt"),
            (Slot::Bottom, "bottom_jeans"),
            (Slot::Shoes, "shoes_sneakers"),
        ]
    );
    assert_eq!(chat.avatar(ad).await.unwrap(), first);

    // Skin and hair colour are free and never locked; a colour that is not an
    // option of the manifest is refused and nothing changes.
    let look = AvatarLook {
        skin: looks.skin[2].into(),
        hair_color: looks.hair_color[8].into(),
        underwear_color: looks.underwear_color[3].into(),
    };
    assert_eq!(
        chat.set_avatar_look(ad, look.clone()).await.unwrap().look,
        look
    );
    assert_eq!(chat.avatar(ad).await.unwrap().look, look);
    assert_eq!(chat.avatar(bo).await.unwrap().look, first.look);
    for bad in [
        AvatarLook {
            skin: "purple".into(),
            ..look.clone()
        },
        AvatarLook {
            skin: "#f4c7a4".into(),
            ..look.clone()
        },
        AvatarLook {
            hair_color: String::new(),
            ..look.clone()
        },
        AvatarLook {
            underwear_color: "#ffffff".into(),
            ..look.clone()
        },
    ] {
        assert!(matches!(
            chat.set_avatar_look(ad, bad).await,
            Err(ServiceError::BadRequest)
        ));
    }
    assert_eq!(chat.avatar(ad).await.unwrap().look, look);
    // A client that does not know the underwear sends none: its colour stays.
    let older = AvatarLook {
        skin: looks.skin[0].into(),
        underwear_color: String::new(),
        ..look.clone()
    };
    let kept = chat.set_avatar_look(ad, older).await.unwrap().look;
    assert_eq!(kept.skin, looks.skin[0]);
    assert_eq!(kept.underwear_color, look.underwear_color);
    chat.set_avatar_look(ad, look.clone()).await.unwrap();
    assert_eq!(chat.avatar(ad).await.unwrap().look, look);

    // Wearing: a locked item is refused (404), so is one that does not exist
    // or a face; the wrong slot is a 400; owned items work and stay.
    let wear = |slot, item: Option<&str>| SetWornRequest {
        slot,
        item: item.map(str::to_owned),
    };
    for (slot, item) in [
        (Slot::Top, "top_hoodie"),
        (Slot::Top, "top_plain_tshirt_red"),
        (Slot::Shoes, "shoes_baby"),
        (Slot::Top, "face_friendly"),
        (Slot::Top, "nothing_like_this"),
    ] {
        assert!(
            matches!(
                chat.set_avatar_worn(ad, wear(slot, Some(item))).await,
                Err(ServiceError::Store(StoreError::NoSuchEquipment))
            ),
            "{item}"
        );
    }
    assert_eq!(
        ServiceError::Store(StoreError::NoSuchEquipment).code(),
        ErrorCode::NotFound
    );
    assert!(matches!(
        chat.set_avatar_worn(ad, wear(Slot::Bottom, Some("top_plain_tshirt")))
            .await,
        Err(ServiceError::BadRequest)
    ));
    let on = chat
        .set_avatar_worn(ad, wear(Slot::Top, Some("top_plain_tshirt_navy")))
        .await
        .unwrap();
    assert!(
        on.worn
            .iter()
            .any(|w| w.slot == Slot::Top && w.item == "top_plain_tshirt_navy")
    );
    assert_eq!(on.worn.len(), 4);
    let on = chat
        .set_avatar_worn(ad, wear(Slot::Hair, Some("hair_braids")))
        .await
        .unwrap();
    assert_eq!(on.worn.len(), 4);
    assert_eq!(chat.avatar(ad).await.unwrap(), on);
    // Top, bottom and hair are always worn; shoes may come off.
    for slot in [Slot::Hair, Slot::Top, Slot::Bottom] {
        assert!(matches!(
            chat.set_avatar_worn(ad, wear(slot, None)).await,
            Err(ServiceError::BadRequest)
        ));
    }
    let bare = chat
        .set_avatar_worn(ad, wear(Slot::Shoes, None))
        .await
        .unwrap();
    assert!(bare.worn.iter().all(|w| w.slot != Slot::Shoes));
    assert!(
        chat.avatar(ad)
            .await
            .unwrap()
            .worn
            .iter()
            .all(|w| w.slot != Slot::Shoes)
    );
    // The other person is untouched.
    assert_eq!(chat.avatar(bo).await.unwrap().worn, first.worn);

    // Clothing chests: a quest can give one, and it shows what it drops.
    let locked_total = CATALOG
        .wardrobe
        .iter()
        .filter(|e| !e.default_unlocked)
        .count();
    let chests = locked_total + 2;
    let keys: Vec<&'static str> = (0..chests)
        .map(|i| &*Box::leak(format!("gear{i}").into_boxed_str()))
        .collect();
    let quests: Vec<NewQuest> = keys
        .iter()
        .map(|key| NewQuest {
            key,
            kind: QuestKind::NoteWritten,
            goal: 1,
            chest: "clothing",
        })
        .collect();
    store.ensure_quests(me, day, &quests).await.unwrap();
    assert_eq!(
        store
            .record_quest_event(me, day, QuestKind::NoteWritten, 1)
            .await
            .unwrap() as usize,
        chests
    );
    let waiting = chat.chests(ad).await.unwrap().chests;
    assert_eq!(waiting.len(), chests);
    assert!(
        waiting
            .iter()
            .all(|c| c.key == "clothing" && c.drops == "clothing")
    );

    // Opening unlocks one item that was not owned, never a creature; opening
    // again shows the same item and adds it once.
    let id = waiting[0].id;
    let opened = chat.open_chest(ad, id).await.unwrap();
    let item = opened.item.clone().unwrap();
    let def = CATALOG.item(&item).unwrap();
    assert!(!def.default_unlocked && !free.contains(&item));
    assert_eq!(opened.kind, "clothing");
    assert_eq!(opened.species, "");
    assert_eq!(opened.slot.as_deref(), Some(def.slot.as_str()));
    assert_eq!(
        (opened.rarity, opened.is_new, opened.count),
        (def.rarity, true, 1)
    );
    assert_eq!(chat.open_chest(ad, id).await.unwrap(), opened);
    let after = chat.avatar(ad).await.unwrap();
    assert_eq!(owned_keys(&after).len(), free.len() + 1);
    assert!(owned_keys(&after).contains(&item));
    assert!(
        after
            .items
            .iter()
            .find(|i| i.key == item)
            .unwrap()
            .first_at_ms
            .is_some()
    );
    assert!(
        chat.creatures(ad)
            .await
            .unwrap()
            .creatures
            .iter()
            .all(|c| c.count == 0)
    );
    // Colours unlock one by one: the other colours of that piece stay locked.
    let piece = item.rsplit_once('_').map_or(item.as_str(), |(p, _)| p);
    assert!(
        after
            .items
            .iter()
            .filter(|i| i.key != item && i.key.starts_with(piece) && !i.default_unlocked)
            .count()
            == 0
            || after
                .items
                .iter()
                .any(|i| i.key != item && i.key.starts_with(piece) && !i.owned)
    );
    // The new item can be worn.
    chat.set_avatar_worn(ad, wear(def.slot, Some(&item)))
        .await
        .unwrap();
    for chest in [id, waiting[1].id] {
        assert!(matches!(
            chat.open_chest(bo, chest).await,
            Err(ServiceError::Store(StoreError::NoSuchChest))
        ));
    }

    // Opening one after the other never gives the same item twice, and every
    // locked item drops once: the chests after the last item turn into
    // creatures.
    let mut seen = std::collections::BTreeSet::from([item.clone()]);
    for chest in &waiting[1..locked_total] {
        let o = chat.open_chest(ad, chest.id).await.unwrap();
        assert_eq!(o.kind, "clothing");
        let key = o.item.clone().unwrap();
        assert!(seen.insert(key.clone()), "{key} dropped twice");
        let def = CATALOG.item(&key).unwrap();
        assert!(!def.default_unlocked && !key.starts_with("face_"));
        assert_eq!(o.rarity, def.rarity);
    }
    assert_eq!(seen.len(), locked_total);
    let all = chat.avatar(ad).await.unwrap();
    assert!(all.items.iter().all(|i| i.owned));
    assert!(
        chat.avatar(bo)
            .await
            .unwrap()
            .items
            .iter()
            .any(|i| !i.owned)
    );
    // Everything is owned: the chest gives a creature, the same on a retry.
    let spare = chat.open_chest(ad, waiting[locked_total].id).await.unwrap();
    assert_eq!(spare.kind, "creature");
    assert!(spare.item.is_none() && !spare.species.is_empty());
    assert_eq!(
        chat.open_chest(ad, waiting[locked_total].id).await.unwrap(),
        spare
    );
    assert_eq!(
        owned_keys(&chat.avatar(ad).await.unwrap()).len(),
        CATALOG.wardrobe.len()
    );

    // Creature chests never drop clothing.
    store
        .ensure_quests(
            me,
            day,
            &[NewQuest {
                key: "plain",
                kind: QuestKind::MealPlanned,
                goal: 1,
                chest: "wooden",
            }],
        )
        .await
        .unwrap();
    store
        .record_quest_event(me, day, QuestKind::MealPlanned, 2)
        .await
        .unwrap();
    let chest = chat.chests(ad).await.unwrap().chests;
    let wooden = chest.iter().find(|c| c.key == "wooden").unwrap();
    assert_eq!(wooden.drops, DropKind::Creature.as_str());
    let o = chat.open_chest(ad, wooden.id).await.unwrap();
    assert_eq!((o.kind.as_str(), o.item, o.slot), ("creature", None, None));
    assert!(!o.species.is_empty());
}

#[laravel::test]
async fn boost_chests_and_using_boost_items(app: Application) {
    use app::protocol::boost::UseBoostRequest;
    use app::protocol::quest::{QuestKind, Rarity};
    use app::quests::{CATALOG, LEVEL_CAP, STAT_BONUS_CAP, add_experience};
    use app::repositories::NewQuest;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let join = async |name: &str| {
        let email = format!("boost-{name}@example.org");
        chat.register(&email, "correct horse", None).await.unwrap()
    };
    let ada = join("ada").await;
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&ada.token, open).await.unwrap();
    let bob = join("bob").await;
    let (ad, bo) = (ada.token.as_str(), bob.token.as_str());
    let me = chat.authenticate(ad).await.unwrap().id;
    let day = "2026-12-07";

    // 23 boost chests and one creature chest, from quests of one kind.
    let keys: Vec<&'static str> = (0..24)
        .map(|i| &*Box::leak(format!("b{i}").into_boxed_str()))
        .collect();
    let quests: Vec<NewQuest> = keys
        .iter()
        .enumerate()
        .map(|(i, key)| NewQuest {
            key,
            kind: QuestKind::NoteWritten,
            goal: 1,
            chest: if i == 0 { "wooden" } else { "boost" },
        })
        .collect();
    store.ensure_quests(me, day, &quests).await.unwrap();
    assert_eq!(
        store
            .record_quest_event(me, day, QuestKind::NoteWritten, 1)
            .await
            .unwrap(),
        24
    );
    let waiting = chat.chests(ad).await.unwrap().chests;
    let creature_chest = waiting.iter().find(|c| c.key == "wooden").unwrap().id;
    let mut boost_chests: Vec<u64> = waiting
        .iter()
        .filter(|c| c.key == "boost")
        .map(|c| {
            assert_eq!(c.drops, "boost");
            c.id
        })
        .collect();
    assert_eq!(boost_chests.len(), 23);
    store
        .open_chest(me, creature_chest, "kettlefox", Rarity::Rare)
        .await
        .unwrap();
    let count = async |token: &str, item: &str| {
        let items = chat.boosts(token).await.unwrap().items;
        items.iter().find(|i| i.key == item).map_or(0, |i| i.count)
    };

    // Opening through the service gives a boost item and no creature or
    // clothing; opening again shows the same item and adds it once.
    let first = boost_chests.pop().unwrap();
    let opened = chat.open_chest(ad, first).await.unwrap();
    let def = CATALOG.boost(opened.item.as_deref().unwrap()).unwrap();
    assert_eq!(
        (opened.kind.as_str(), opened.species.as_str()),
        ("boost", "")
    );
    assert_eq!(
        (
            opened.rarity,
            opened.is_new,
            opened.count,
            opened.slot.as_deref()
        ),
        (def.rarity, true, 1, None)
    );
    assert_eq!(chat.open_chest(ad, first).await.unwrap(), opened);
    assert_eq!(count(ad, def.key).await, 1);
    assert!(chat.boosts(bo).await.unwrap().items.is_empty());
    assert!(matches!(
        chat.open_chest(bo, boost_chests[0]).await,
        Err(ServiceError::Store(StoreError::NoSuchChest))
    ));
    assert!(
        chat.creatures(ad)
            .await
            .unwrap()
            .creatures
            .iter()
            .all(|c| c.species == "kettlefox" || c.count == 0)
    );

    // Known items to use, because the drops above are random. They stack, and
    // a chest that is opened again adds nothing.
    // The random drop above may be one of these, so count from what is there.
    let base = count(ad, "xp_potion").await;
    let tonics = count(ad, "health_tonic").await;
    let elixirs = count(ad, "grand_xp_elixir").await;
    let mut granted = Vec::new();
    for (item, rarity, times) in [
        ("xp_potion", Rarity::Rare, 2),
        ("health_tonic", Rarity::Rare, 12),
        ("grand_xp_elixir", Rarity::Legendary, 8),
    ] {
        for _ in 0..times {
            let chest = boost_chests.pop().unwrap();
            let o = store
                .open_boost_chest(me, chest, item, rarity)
                .await
                .unwrap();
            let again = store
                .open_boost_chest(me, chest, "berry_snack", Rarity::Common)
                .await
                .unwrap();
            assert_eq!(again, o);
            granted.push(o);
        }
    }
    assert_eq!(count(ad, "xp_potion").await, base + 2);
    assert_eq!(count(ad, "health_tonic").await, tonics + 12);
    assert_eq!(count(ad, "grand_xp_elixir").await, elixirs + 8);
    assert!(granted.iter().filter(|o| o.is_new).count() >= 2);

    let request = |item: &str, species: &str, id: &str| UseBoostRequest {
        item: item.into(),
        species: species.into(),
        request_id: id.into(),
    };
    let kettlefox = CATALOG.creature("kettlefox").unwrap();
    let creature = async |token: &str, species: &str| {
        let dex = chat.creatures(token).await.unwrap().creatures;
        dex.into_iter().find(|c| c.species == species).unwrap()
    };

    // What a client may not do: use what it does not have, on what it does not
    // own, or without a usable request id.
    for (token, item, species) in [
        (bo, "xp_potion", "kettlefox"),
        (ad, "xp_potion", "mossling"),
        (ad, "xp_potion", "no_such_species"),
    ] {
        assert!(matches!(
            chat.use_boost(token, request(item, species, "x")).await,
            Err(ServiceError::Store(StoreError::NoSuchCreature))
        ));
        assert!(matches!(
            chat.preview_boost(token, request(item, species, "x")).await,
            Err(ServiceError::Store(StoreError::NoSuchCreature))
        ));
    }
    for item in ["speed_tonic", "no_such_item"] {
        // The random drop above may have been a speed tonic.
        if count(ad, item).await > 0 {
            continue;
        }
        assert!(matches!(
            chat.use_boost(ad, request(item, "kettlefox", "x")).await,
            Err(ServiceError::Store(StoreError::NoSuchBoost))
        ));
    }
    for id in [String::new(), "x".repeat(65)] {
        assert!(matches!(
            chat.use_boost(ad, request("xp_potion", "kettlefox", &id))
                .await,
            Err(ServiceError::BadRequest)
        ));
    }
    assert_eq!(
        ServiceError::Store(StoreError::NoSuchBoost).code(),
        ErrorCode::NotFound
    );
    assert_eq!(count(ad, "xp_potion").await, base + 2);
    assert_eq!(creature(ad, "kettlefox").await.level, 1);

    // A preview shows what a use would do and changes nothing.
    let preview = chat
        .preview_boost(ad, request("xp_potion", "kettlefox", "p"))
        .await
        .unwrap();
    let want = add_experience(1, 0, 60);
    assert_eq!(
        (
            preview.used,
            preview.level_before,
            preview.level,
            preview.experience_gained
        ),
        (false, 1, want.level, 60)
    );
    assert!(preview.leveled_up && preview.blocked.is_none());
    assert_eq!(preview.creature.level, want.level);
    assert_eq!(preview.creature.experience, want.experience);
    assert_eq!(preview.creature.stats, kettlefox.stats_at(want.level));
    assert_eq!(
        (preview.count, creature(ad, "kettlefox").await.level),
        (base + 2, 1)
    );

    // Using one removes one item and applies the effect once, however often the
    // request is repeated.
    let used = chat
        .use_boost(ad, request("xp_potion", "kettlefox", "r1"))
        .await
        .unwrap();
    assert!(used.used && used.leveled_up);
    assert_eq!((used.level, used.count), (want.level, base + 1));
    assert_eq!(used.creature.experience, want.experience);
    for _ in 0..3 {
        assert_eq!(
            chat.use_boost(ad, request("xp_potion", "kettlefox", "r1"))
                .await
                .unwrap(),
            used
        );
    }
    assert_eq!(count(ad, "xp_potion").await, base + 1);
    assert_eq!(creature(ad, "kettlefox").await.level, want.level);
    // Another request id is another use.
    chat.use_boost(ad, request("xp_potion", "kettlefox", "r2"))
        .await
        .unwrap();
    assert_eq!(count(ad, "xp_potion").await, base);

    // A stat booster adds to one stat for good: 2 a use, up to the cap, and
    // after that the item is kept and the app is told why.
    let before = creature(ad, "kettlefox").await;
    let mut gained = 0;
    for n in 0..5 {
        let r = chat
            .use_boost(ad, request("health_tonic", "kettlefox", &format!("t{n}")))
            .await
            .unwrap();
        assert_eq!(
            (r.used, r.stat.as_deref(), r.stat_gained),
            (true, Some("health"), 2)
        );
        assert_eq!((r.level, r.experience_gained), (before.level, 0));
        gained += r.stat_gained;
    }
    assert_eq!(gained, STAT_BONUS_CAP);
    let now = creature(ad, "kettlefox").await;
    assert_eq!(now.bonus.health, STAT_BONUS_CAP);
    assert_eq!(now.stats.health, before.stats.health + STAT_BONUS_CAP);
    assert_eq!(
        (now.stats.attack, now.level),
        (before.stats.attack, before.level)
    );
    assert_eq!(count(ad, "health_tonic").await, tonics + 12 - 5);
    for id in ["t5", "t5"] {
        let r = chat
            .use_boost(ad, request("health_tonic", "kettlefox", id))
            .await
            .unwrap();
        assert_eq!(
            (r.used, r.blocked.as_deref(), r.stat_gained),
            (false, Some("stat_cap"), 0)
        );
        assert_eq!(r.count, tonics + 7);
    }
    assert_eq!(count(ad, "health_tonic").await, tonics + 7);
    assert_eq!(creature(ad, "kettlefox").await.bonus.health, STAT_BONUS_CAP);
    let blocked = chat
        .preview_boost(ad, request("health_tonic", "kettlefox", "p2"))
        .await
        .unwrap();
    assert_eq!(blocked.blocked.as_deref(), Some("stat_cap"));

    // Experience stops at the level cap: the last elixirs are kept.
    let mut used_up = 0;
    let mut stopped = None;
    for n in 0..8 {
        let r = chat
            .use_boost(
                ad,
                request("grand_xp_elixir", "kettlefox", &format!("e{n}")),
            )
            .await
            .unwrap();
        if r.used {
            used_up += 1;
        } else {
            stopped = Some(r);
            break;
        }
    }
    let stopped = stopped.expect("2610 experience takes fewer than 8 elixirs of 400");
    assert_eq!(stopped.blocked.as_deref(), Some("max_level"));
    assert_eq!((stopped.level, stopped.experience_gained), (LEVEL_CAP, 0));
    assert_eq!(count(ad, "grand_xp_elixir").await, elixirs + 8 - used_up);
    assert!(8 - used_up >= 1);
    let capped = creature(ad, "kettlefox").await;
    assert_eq!(
        (capped.level, capped.next_level_experience),
        (LEVEL_CAP, None)
    );
    // Food does nothing at the cap either, and a booster still works.
    assert_eq!(
        chat.preview_boost(ad, request("grand_xp_elixir", "kettlefox", "p3"))
            .await
            .unwrap()
            .blocked
            .as_deref(),
        Some("max_level")
    );
    // Nothing of ada's changed for bob.
    assert!(chat.boosts(bo).await.unwrap().items.is_empty());
}

const SECRET: &str = "sk-live-0123456789-secret";
const KEY_A: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
const KEY_B: &str = "HyAhIiMkJSYnKCkqKywtLi8wMTIzNDU2Nzg5Ojs8PT4=";
const NAME: &str = "ai_key_parsing";

async fn service_with_key(key: Option<&str>) -> HouseholdService {
    HouseholdService::new(ServiceConfig {
        secrets_key: key.map(|k| app::Secret::new(k.to_owned())),
        ..ServiceConfig::default()
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn server_secrets_are_encrypted_and_follow_the_key(_app: Application) {
    let store = Repository;
    let keyed = service_with_key(Some(KEY_A)).await;
    assert!(keyed.secret(NAME).await.unwrap().is_none());

    keyed
        .store_secret(NAME, app::Secret::new(SECRET.into()))
        .await
        .unwrap();
    // The database holds ciphertext only; the server code reads it back.
    let stored = store.secret_ciphertext(NAME).await.unwrap().unwrap();
    assert!(!stored.contains(SECRET));
    assert_eq!(keyed.secret(NAME).await.unwrap().unwrap().expose(), SECRET);

    // A replacement works at once, without a restart.
    keyed
        .store_secret(NAME, app::Secret::new("sk-newer".into()))
        .await
        .unwrap();
    assert_eq!(
        keyed.secret(NAME).await.unwrap().unwrap().expose(),
        "sk-newer"
    );
    assert_ne!(
        store.secret_ciphertext(NAME).await.unwrap().unwrap(),
        stored
    );

    // Empty, huge and oddly named secrets are refused.
    for (name, value) in [
        (NAME, String::new()),
        (NAME, "x".repeat(9000)),
        ("Bad Name", "x".into()),
    ] {
        assert!(matches!(
            keyed.store_secret(name, app::Secret::new(value)).await,
            Err(ServiceError::InvalidSetting)
        ));
    }

    // Another key cannot open it: it reads as not there, and saving again fixes it.
    let other = service_with_key(Some(KEY_B)).await;
    assert!(other.secret(NAME).await.unwrap().is_none());
    other
        .store_secret(NAME, app::Secret::new("sk-again".into()))
        .await
        .unwrap();
    assert_eq!(
        other.secret(NAME).await.unwrap().unwrap().expose(),
        "sk-again"
    );

    // Without a key nothing is saved, with a clear answer; removing still works.
    let keyless = service_with_key(None).await;
    let refused = keyless
        .store_secret(NAME, app::Secret::new(SECRET.into()))
        .await
        .unwrap_err();
    assert!(matches!(refused, ServiceError::SecretsKeyMissing));
    assert_eq!(refused.code(), ErrorCode::SecretsKeyMissing);
    assert!(!refused.to_string().contains(SECRET));
    assert!(keyless.secret(NAME).await.unwrap().is_none());
    keyless.clear_secret(NAME).await.unwrap();
    assert!(store.secret_ciphertext(NAME).await.unwrap().is_none());
}

#[laravel::test]
async fn a_bad_secrets_key_stops_the_server_from_starting(_app: Application) {
    let config = ServiceConfig {
        secrets_key: Some(app::Secret::new("too short".into())),
        ..ServiceConfig::default()
    };
    assert!(matches!(
        HouseholdService::new(config).await,
        Err(ServiceError::InvalidSecretsKey)
    ));
}

#[laravel::test]
async fn the_admin_can_replace_a_secret_but_never_read_it(_app: Application) {
    let store = Repository;
    let keyed = service_with_key(Some(KEY_A)).await;
    let ada = keyed
        .register("ada@example.org", "correct horse", None)
        .await
        .unwrap();
    keyed
        .update_settings(
            &ada.token,
            ServerSettings {
                registration: RegistrationMode::Open,
            },
        )
        .await
        .unwrap();
    let bob = keyed
        .register("bob@example.org", "hunter2hunter2", None)
        .await
        .unwrap();
    let replace = |value: &str| SecretChange::Replace {
        value: value.to_owned(),
    };

    let start = keyed.secrets(&ada.token).await.unwrap();
    assert!(start.key_configured);
    assert_eq!(start.secrets[0].name, NAME);
    assert_eq!(start.secrets[0].status, SecretStatus::NotSet);

    // Saving gives "set" and an answer without the value; the server can read it.
    let state = keyed
        .change_secret(&ada.token, NAME, replace(SECRET))
        .await
        .unwrap();
    assert_eq!(state.status, SecretStatus::Set);
    let shown = serde_json::to_string(&keyed.secrets(&ada.token).await.unwrap()).unwrap();
    assert!(!shown.contains(SECRET) && !format!("{state:?}").contains(SECRET));
    assert_eq!(keyed.secret(NAME).await.unwrap().unwrap().expose(), SECRET);

    // The admin replaces it, and the server uses the new one at once.
    keyed
        .change_secret(&ada.token, NAME, replace("sk-newer"))
        .await
        .unwrap();
    assert_eq!(
        keyed.secret(NAME).await.unwrap().unwrap().expose(),
        "sk-newer"
    );

    // A name that is not the admin's to change is not found, and neither is
    // anything for someone who is not the admin.
    assert!(matches!(
        keyed
            .change_secret(&ada.token, "other_token", replace("x"))
            .await,
        Err(ServiceError::NotFound)
    ));
    for token in [bob.token.as_str(), "nope"] {
        assert!(matches!(
            keyed.secrets(token).await,
            Err(ServiceError::NotFound)
        ));
        for change in [replace("x"), SecretChange::Clear] {
            assert!(matches!(
                keyed.change_secret(token, NAME, change).await,
                Err(ServiceError::NotFound)
            ));
        }
    }
    assert_eq!(
        keyed.secret(NAME).await.unwrap().unwrap().expose(),
        "sk-newer"
    );

    // A key that cannot open it shows as unreadable.
    let other = service_with_key(Some(KEY_B)).await;
    assert_eq!(
        other.secrets(&ada.token).await.unwrap().secrets[0].status,
        SecretStatus::Unreadable
    );

    // Without a key nothing is saved, with a clear answer; removing still works.
    let keyless = service_with_key(None).await;
    assert!(!keyless.secrets(&ada.token).await.unwrap().key_configured);
    assert!(matches!(
        keyless
            .change_secret(&ada.token, NAME, replace(SECRET))
            .await,
        Err(ServiceError::SecretsKeyMissing)
    ));
    let cleared = keyless
        .change_secret(&ada.token, NAME, SecretChange::Clear)
        .await
        .unwrap();
    assert_eq!(cleared.status, SecretStatus::NotSet);
    assert!(store.secret_ciphertext(NAME).await.unwrap().is_none());
}

#[laravel::test]
async fn cooking_shopping_and_routines_count_towards_quests(app: Application) {
    use app::protocol::quest::QuestKind;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let ada = chat
        .register("habits-ada@example.org", "correct horse", None)
        .await
        .unwrap();
    let ad = ada.token.as_str();
    let me = chat.authenticate(ad).await.unwrap().id;
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
        .to_string();
    let kinds = [
        QuestKind::MealCooked,
        QuestKind::ShoppingTicked,
        QuestKind::RoutineDone,
    ];
    let mine: Vec<_> = kinds
        .iter()
        .map(|kind| app::repositories::NewQuest {
            key: kind.as_str(),
            kind: *kind,
            goal: 2,
            chest: "wooden",
        })
        .collect();
    store.ensure_quests(me, &today, &mine).await.unwrap();
    let progress = async |kind: QuestKind| {
        let quests = chat.quests(ad).await.unwrap().quests;
        quests
            .into_iter()
            .find(|q| q.key == kind.as_str())
            .map(|q| q.progress)
    };

    // Cook mode finished: one recipe counts once a day, a missing one is refused.
    let recipe = chat
        .create_recipe(
            ad,
            CreateRecipe {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: RecipeFields {
                    title: "Soup".into(),
                    ..RecipeFields::default()
                },
            },
        )
        .await
        .unwrap();
    chat.recipe_cooked(ad, recipe.id).await.unwrap();
    chat.recipe_cooked(ad, recipe.id).await.unwrap();
    assert_eq!(progress(QuestKind::MealCooked).await, Some(1));
    assert!(chat.recipe_cooked(ad, recipe.id + 1000).await.is_err());
    chat.delete_recipe(ad, recipe.id).await.unwrap();
    assert!(chat.recipe_cooked(ad, recipe.id).await.is_err());

    // Adding an item does not count; ticking it into the basket does, once.
    let list = chat
        .create_shopping_list(
            ad,
            CreateShoppingList {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                name: "Weekly".into(),
            },
        )
        .await
        .unwrap();
    let fields = ShoppingFields {
        list: list.id,
        name: "Salt".into(),
        ..ShoppingFields::default()
    };
    let salt = chat
        .create_shopping_item(
            ad,
            CreateShoppingItem {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: fields.clone(),
            },
        )
        .await
        .unwrap();
    assert_eq!(progress(QuestKind::ShoppingTicked).await, Some(0));
    for ticked in [true, false, true] {
        let change = ShoppingFields {
            ticked,
            ..fields.clone()
        };
        chat.update_shopping_item(ad, salt.id, change)
            .await
            .unwrap();
    }
    assert_eq!(progress(QuestKind::ShoppingTicked).await, Some(1));

    // A routine checked for a day counts as a routine, not as a task.
    let routine = chat
        .create_task(ad, new_routine(TaskSpace::Personal, "Water plants", 3))
        .await
        .unwrap();
    chat.check_task(ad, routine.id, Some(today.clone()))
        .await
        .unwrap();
    assert_eq!(progress(QuestKind::RoutineDone).await, Some(1));
}

#[laravel::test]
async fn daily_quests_follow_habits_and_anything_counts(app: Application) {
    use app::protocol::quest::QuestKind;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let ada = chat
        .register("habit-pick@example.org", "correct horse", None)
        .await
        .unwrap();
    let ad = ada.token.as_str();
    let me = chat.authenticate(ad).await.unwrap().id;
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let day = |back: i64| {
        today
            .checked_sub(jiff::Span::new().days(back))
            .unwrap()
            .to_string()
    };
    // Ada cooked a few days ago and wrote a note; a note is no habit, and
    // what she did a month ago is forgotten.
    store
        .record_quest_event(me, &day(3), QuestKind::MealCooked, 1)
        .await
        .unwrap();
    store
        .record_quest_event(me, &day(2), QuestKind::NoteWritten, 2)
        .await
        .unwrap();
    store
        .record_quest_event(me, &day(30), QuestKind::BillPaid, 3)
        .await
        .unwrap();
    let quests = chat.quests(ad).await.unwrap().quests;
    let kinds: Vec<&str> = quests.iter().map(|q| q.kind.as_str()).collect();
    assert_eq!(kinds, ["meal_cooked", "any_activity", "meal_cooked"]);

    // One cooked recipe counts for both cooking quests and for the catch-all.
    let recipe = chat
        .create_recipe(
            ad,
            CreateRecipe {
                key: Uuid::new_v4(),
                space: TaskSpace::Personal,
                fields: RecipeFields {
                    title: "Soup".into(),
                    ..RecipeFields::default()
                },
            },
        )
        .await
        .unwrap();
    chat.recipe_cooked(ad, recipe.id).await.unwrap();
    let quests = chat.quests(ad).await.unwrap().quests;
    let progress: Vec<u32> = quests.iter().map(|q| q.progress).collect();
    // Saving the recipe counted for the catch-all too.
    assert_eq!(progress, [1, 2, 1]);
}

#[laravel::test]
async fn weekly_quests_count_across_the_week_and_cleared_days(app: Application) {
    use app::protocol::quest::QuestKind;
    use app::repositories::NewQuest;

    let chat: Arc<HouseholdService> = app.resolve::<HouseholdService>().await.into();
    let store = Repository;
    let join = async |email: &str| {
        let session = chat.register(email, "correct horse", None).await.unwrap();
        let id = chat.authenticate(&session.token).await.unwrap().id;
        (session.token, id)
    };
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
        .to_string();
    let (monday, sunday) = app::quests::week_of(&today).unwrap();

    // A new person gets two weekly quests: anything, and cleared days.
    let (new, _) = join("weekly-new@example.org").await;
    let open = ServerSettings {
        registration: RegistrationMode::Open,
    };
    chat.update_settings(&new, open).await.unwrap();
    let read = chat.quests(&new).await.unwrap();
    assert_eq!(read.week_ends, sunday);
    let kinds: Vec<&str> = read.weekly.iter().map(|q| q.kind.as_str()).collect();
    assert_eq!(kinds, ["any_activity", "dailies_cleared"]);
    assert!(read.weekly.iter().all(|q| q.chest == "royal"));
    assert_eq!(chat.quests(&new).await.unwrap(), read);

    // Ada's day has one quest; her week a small catch-all and one cleared day.
    let (ad, me) = join("weekly-ada@example.org").await;
    let quest = |key, kind, goal, chest| NewQuest {
        key,
        kind,
        goal,
        chest,
    };
    store
        .ensure_quests(
            me,
            &today,
            &[quest("cook_1", QuestKind::MealCooked, 1, "wooden")],
        )
        .await
        .unwrap();
    store
        .ensure_week_quests(
            me,
            &monday,
            &[
                quest("week_any", QuestKind::AnyActivity, 3, "royal"),
                quest("week_cleared", QuestKind::DailiesCleared, 1, "royal"),
            ],
        )
        .await
        .unwrap();
    let new_recipe = |title: &str| CreateRecipe {
        key: Uuid::new_v4(),
        space: TaskSpace::Personal,
        fields: RecipeFields {
            title: title.into(),
            ..RecipeFields::default()
        },
    };
    let soup = chat.create_recipe(&ad, new_recipe("Soup")).await.unwrap();
    let weekly = async || chat.quests(&ad).await.unwrap().weekly;
    assert_eq!(
        weekly()
            .await
            .iter()
            .map(|q| q.progress)
            .collect::<Vec<_>>(),
        [1, 0]
    );
    // Cooking clears the day, which counts once for the week.
    chat.recipe_cooked(&ad, soup.id).await.unwrap();
    let after = weekly().await;
    assert_eq!(after.iter().map(|q| q.progress).collect::<Vec<_>>(), [2, 1]);
    assert!(after[1].chest_id.is_some());
    let stew = chat.create_recipe(&ad, new_recipe("Stew")).await.unwrap();
    chat.recipe_cooked(&ad, stew.id).await.unwrap();
    let last = weekly().await;
    assert_eq!(last.iter().map(|q| q.progress).collect::<Vec<_>>(), [3, 1]);
    // One wooden chest for the day, a royal one for each weekly quest.
    let mut chests: Vec<String> = chat
        .chests(&ad)
        .await
        .unwrap()
        .chests
        .into_iter()
        .map(|c| c.key)
        .collect();
    chests.sort();
    assert_eq!(chests, ["royal", "royal", "wooden"]);
}
