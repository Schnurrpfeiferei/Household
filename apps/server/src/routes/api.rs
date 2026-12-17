//! The REST API. Laravel puts `/api` in front of these paths. They come from
//! `protocol`, which spells it out, so it is taken off here.

use crate::protocol::{
    ai, avatar, battle, boost, calendar, contact, document, house, household, hub, import,
    inventory, meal, money, note, online, pantry, profile, quest, recipe, rest, secret, shopping,
    task, wishlist, world,
};
use laravel::http::middleware::{LimitBody, Throttle};
use laravel::routing::Router;

use crate::config::{ApiLimits, Documents};
use crate::http::handlers::api as h;
use crate::http::middleware::authenticate;

/// A path of `protocol` as the API group wants it.
fn path(full: &'static str) -> &'static str {
    full.strip_prefix("/api").unwrap_or(full)
}

pub fn routes(route: &mut Router, limits: &ApiLimits, documents: &Documents) {
    // Guessing passwords or invites and creating accounts get a tighter limit.
    route
        .middleware(Throttle::per_minute(limits.sign_ins_per_minute).bucket("sign-in"))
        .group(|route| {
            route.post(path(rest::LOGIN_PATH), h::login);
            route.post(path(rest::REGISTER_PATH), h::register);
            route.post(path(rest::INVITE_CHECK_PATH), h::check_invite);
            route.post(
                path(household::INVITE_CHECK_PATH),
                h::preview_household_invite,
            );
        });

    // Not behind `authenticate`: a caller who is not the admin must get the
    // answer for a path that does not exist, signed in or not.
    route.get(path(rest::SETTINGS_PATH), h::settings);
    route.put(path(rest::SETTINGS_PATH), h::update_settings);
    route.get(path(secret::SECRETS_PATH), h::secrets);
    route.put("/admin/secrets/{name}", h::change_secret);
    route.get(path(ai::AI_PATH), h::ai_settings);
    route.put("/admin/ai/{job}", h::update_ai_job);
    route.get(path(rest::INVITES_PATH), h::invites);
    route.post(path(rest::INVITES_PATH), h::create_invite);
    route.delete("/admin/invites/{invite}", h::cancel_invite);

    // The Hub (#281). Instances sign their calls, so these are not behind
    // `authenticate`; a server that is not a Hub answers 404.
    route.post("/hub/{method}", crate::http::handlers::hub::call);
    route.get(
        path(hub::ADMIN_INSTANCES_PATH),
        crate::http::handlers::hub::instances,
    );
    route.post(
        "/admin/hub/instances/{instance}/ban",
        crate::http::handlers::hub::ban,
    );
    route.post(
        "/admin/hub/instances/{instance}/unban",
        crate::http::handlers::hub::unban,
    );
    {
        use crate::http::handlers::hub as hub_h;
        route.get(path(hub::ADMIN_EVENTS_PATH), hub_h::admin_events);
        route.post(path(hub::ADMIN_EVENTS_PATH), hub_h::create_event);
        route.get(path(hub::ADMIN_RAIDS_PATH), hub_h::admin_raids);
        route.post(path(hub::ADMIN_RAIDS_PATH), hub_h::create_raid);
    }
    route.get(
        path(online::ADMIN_HUB_PATH),
        crate::http::handlers::hub::connection,
    );
    route.put(
        path(online::ADMIN_HUB_PATH),
        crate::http::handlers::hub::connect,
    );
    route.delete(
        path(online::ADMIN_HUB_PATH),
        crate::http::handlers::hub::disconnect,
    );
    route.post(
        path(online::ADMIN_HUB_VERIFY_PATH),
        crate::http::handlers::hub::verify,
    );

    route.middleware(authenticate).group(|route| {
        route.get(
            path(online::ONLINE_PATH),
            crate::http::handlers::hub::online,
        );
        route.put(
            path(online::ONLINE_PATH),
            crate::http::handlers::hub::join_online,
        );
        route.delete(
            path(online::ONLINE_PATH),
            crate::http::handlers::hub::leave_online,
        );
        route.put(
            path(online::ONLINE_TEAM_PATH),
            crate::http::handlers::hub::set_team,
        );
        route.get(
            path(online::ONLINE_ARENA_PATH),
            crate::http::handlers::hub::arena,
        );
        route.post(
            path(online::ONLINE_DUELS_PATH),
            crate::http::handlers::hub::fight,
        );
        route.get("/online/duels/{duel}", crate::http::handlers::hub::duel);
        route.get(
            "/online/leaderboards/{board}",
            crate::http::handlers::hub::leaderboard,
        );
        route.get(
            path(online::ONLINE_LEAGUE_PATH),
            crate::http::handlers::hub::league,
        );
        route.get(
            path(online::ONLINE_SEASON_PATH),
            crate::http::handlers::hub::season,
        );
        route.post(
            "/online/season/tiers/{tier}",
            crate::http::handlers::hub::claim_tier,
        );
        {
            use crate::http::handlers::hub as hub_h;
            route.get(path(online::ONLINE_FRIENDS_PATH), hub_h::friends);
            route.post(path(online::ONLINE_FRIENDS_PATH), hub_h::add_friend);
            route.delete("/online/friends/{friend}", hub_h::remove_friend);
            route.post("/online/friends/{friend}/accept", hub_h::accept_friend);
            route.get("/online/friends/{friend}/visit", hub_h::visit);
            route.post("/online/friends/{friend}/like", hub_h::like);
            route.post("/online/friends/{friend}/gift", hub_h::gift);
            route.get(path(online::ONLINE_INBOX_PATH), hub_h::inbox);
            route.post("/online/gifts/{gift}/claim", hub_h::claim_gift);
            route.post(path(online::ONLINE_TRADES_PATH), hub_h::offer_trade);
            route.post("/online/trades/{trade}", hub_h::act_trade);
            route.post("/online/trades/{trade}/claim", hub_h::claim_trade);
            route.get(path(online::ONLINE_EVENTS_PATH), hub_h::events);
            route.post("/online/events/{event}/claim", hub_h::claim_event);
            route.get(path(online::ONLINE_RAID_PATH), hub_h::raid);
            route.post("/online/raid/attack", hub_h::attack_raid);
            route.post("/online/raid/{raid}/claim", hub_h::claim_raid);
            route.get(path(online::ONLINE_RECIPES_PATH), hub_h::recipes);
            route.post(path(online::ONLINE_RECIPES_PATH), hub_h::share_recipe);
            route.get("/online/recipes/{recipe}", hub_h::shared_recipe);
            route.post("/online/recipes/{recipe}/copy", hub_h::copy_recipe);
        }
        route.get(path(rest::SESSION_PATH), h::session);
        route.get(path(rest::CHANNELS_PATH), h::channels);
        route.post(path(rest::LOGOUT_PATH), h::logout);
        route.post(path(rest::PASSWORD_PATH), h::change_password);
        route.get("/channels/{channel}/messages", h::history);
        route.post("/channels/{channel}/messages", h::send_message);

        route.get(path(profile::PROFILE_PATH), h::read_profile);
        route.post(path(profile::PROFILE_PATH), h::update_profile);
        // Room for the largest picture in base64 and the JSON around it.
        route.middleware(LimitBody::megabytes(8)).group(|route| {
            route.get(path(profile::PICTURE_PATH), h::picture);
            route.put(path(profile::PICTURE_PATH), h::set_picture);
            route.get("/users/{user}/picture", h::member_picture);
            route.delete(path(profile::PICTURE_PATH), h::remove_picture);
        });

        route.get(path(household::HOUSEHOLDS_PATH), h::households);
        route.post(path(household::HOUSEHOLDS_PATH), h::create_household);
        route.post(
            path(household::INVITE_ACCEPT_PATH),
            h::accept_household_invite,
        );
        route.get("/households/{household}", h::read_household);
        route.delete("/households/{household}/members/{user}", h::remove_member);
        route.post(
            "/households/{household}/invites",
            h::create_household_invite,
        );
        route.delete(
            "/households/{household}/invites/{invite}",
            h::cancel_household_invite,
        );

        route.get(path(contact::CONTACTS_PATH), h::contacts);
        route.post(path(contact::CONTACTS_PATH), h::create_contact);
        route.put("/contacts/{contact}", h::update_contact);
        route.delete("/contacts/{contact}", h::delete_contact);

        route.get(path(inventory::ITEMS_PATH), h::items);
        route.post(path(inventory::ITEMS_PATH), h::create_item);
        route.put("/items/{item}", h::update_item);
        route.delete("/items/{item}", h::delete_item);

        route.get(path(document::DOCUMENTS_PATH), h::documents);
        route.put("/documents/{document}", h::update_document);
        route.delete("/documents/{document}", h::delete_document);
        route.get("/documents/{document}/file", h::download_document);
        route.post(path(document::FOLDERS_PATH), h::create_folder);
        route.put("/document-folders/{folder}", h::update_folder);
        route.delete("/document-folders/{folder}", h::delete_folder);
        // The file is the body; room for the largest one and a little more.
        route
            .middleware(LimitBody::megabytes(documents.max_mb as usize + 1))
            .group(|route| {
                route.post(path(document::DOCUMENTS_PATH), h::upload_document);
            });

        route.post(path(import::IMPORTS_PATH), h::create_import);
        // The photo is the body: room for the largest one and a little more.
        route.middleware(LimitBody::megabytes(11)).group(|route| {
            route.post("/imports/photo", h::create_photo_import);
        });
        route.get("/imports/{job}", h::import_job);
        route.post("/receipts/read", h::create_receipt_read);

        route.get(path(recipe::RECIPES_PATH), h::recipes);
        route.post(path(recipe::RECIPES_PATH), h::create_recipe);
        route.post("/recipes/complete", h::complete_recipe);
        route.put("/recipes/{recipe}", h::update_recipe);
        route.delete("/recipes/{recipe}", h::delete_recipe);
        route.post("/recipes/{recipe}/cooked", h::recipe_cooked);

        route.get(path(wishlist::PEOPLE_PATH), h::people);
        route.post(path(wishlist::PEOPLE_PATH), h::create_person);
        route.put("/people/{person}", h::rename_person);
        route.delete("/people/{person}", h::delete_person);

        route.get(path(wishlist::WISHES_PATH), h::wishes);
        route.post(path(wishlist::WISHES_PATH), h::create_wish);
        route.put("/wishes/{wish}", h::update_wish);
        route.delete("/wishes/{wish}", h::delete_wish);

        route.get(path(shopping::SHOPPING_LISTS_PATH), h::shopping_lists);
        route.post(path(shopping::SHOPPING_LISTS_PATH), h::create_shopping_list);
        route.put("/shopping-lists/{list}", h::rename_shopping_list);
        route.delete("/shopping-lists/{list}", h::delete_shopping_list);
        route.post("/shopping-lists/{list}/recipe", h::add_recipe_to_list);

        route.get(path(shopping::SHOPPING_ITEMS_PATH), h::shopping_items);
        route.post(path(shopping::SHOPPING_ITEMS_PATH), h::create_shopping_item);
        route.put("/shopping-items/{item}", h::update_shopping_item);
        route.delete("/shopping-items/{item}", h::delete_shopping_item);

        route.get(path(meal::MEAL_PLANS_PATH), h::meal_plans);
        route.post(path(meal::MEAL_PLANS_PATH), h::create_meal_plan);
        route.put("/meal-plans/{plan}", h::rename_meal_plan);
        route.delete("/meal-plans/{plan}", h::delete_meal_plan);
        route.post("/meal-plans/{plan}/shopping", h::add_plan_to_list);

        route.get(path(money::EXPENSE_CATEGORIES_PATH), h::expense_categories);
        route.post(
            path(money::EXPENSE_CATEGORIES_PATH),
            h::create_expense_category,
        );
        route.put("/expense-categories/{category}", h::rename_expense_category);
        route.delete("/expense-categories/{category}", h::delete_expense_category);

        route.get(path(money::EXPENSES_PATH), h::expenses);
        route.post(path(money::EXPENSES_PATH), h::create_expense);
        route.put("/expenses/{expense}", h::update_expense);
        route.delete("/expenses/{expense}", h::delete_expense);

        route.get(path(money::BUDGETS_PATH), h::budgets);
        route.post(path(money::BUDGETS_PATH), h::create_budget);
        route.put("/budgets/{budget}", h::update_budget);
        route.delete("/budgets/{budget}", h::delete_budget);

        route.get(path(money::BILLS_PATH), h::bills);
        route.post(path(money::BILLS_PATH), h::create_bill);
        route.put("/bills/{bill}", h::update_bill);
        route.delete("/bills/{bill}", h::delete_bill);
        route.post("/bills/{bill}/pay", h::pay_bill);

        route.get(path(money::SAVING_GOALS_PATH), h::saving_goals);
        route.post(path(money::SAVING_GOALS_PATH), h::create_saving_goal);
        route.put("/saving-goals/{goal}", h::update_saving_goal);
        route.delete("/saving-goals/{goal}", h::delete_saving_goal);

        route.get(path(money::SAVING_ENTRIES_PATH), h::saving_entries);
        route.post(path(money::SAVING_ENTRIES_PATH), h::create_saving_entry);
        route.delete("/saving-entries/{entry}", h::delete_saving_entry);

        route.get(path(money::RECEIPTS_PATH), h::receipts);
        route.post(path(money::RECEIPTS_PATH), h::create_receipt);
        route.put("/receipts/{receipt}", h::update_receipt);
        route.delete("/receipts/{receipt}", h::delete_receipt);

        route.get(path(money::MONEY_CURRENCY_PATH), h::money_currency);
        route.put(path(money::MONEY_CURRENCY_PATH), h::set_money_currency);

        route.get(path(meal::MEALS_PATH), h::meals);
        route.post(path(meal::MEALS_PATH), h::create_meal);
        route.put("/meals/{meal}", h::update_meal);
        route.delete("/meals/{meal}", h::delete_meal);

        route.get(path(pantry::PANTRY_PATH), h::pantry);
        route.post(path(pantry::PANTRY_PATH), h::add_staple);
        route.post(path(pantry::PANTRY_RESET_PATH), h::reset_pantry);
        route.delete("/pantry/{staple}", h::remove_staple);

        route.get(path(task::TASKS_PATH), h::tasks);
        route.post(path(task::TASKS_PATH), h::create_task);
        route.put("/tasks/{task}", h::set_task_done);
        route.delete("/tasks/{task}", h::delete_task);
        route.put("/tasks/{task}/edit", h::update_task);
        route.post("/tasks/{task}/check", h::check_task);

        route.get(path(note::NOTES_PATH), h::notes);
        route.post(path(note::NOTES_PATH), h::create_note);
        route.put("/notes/{note}", h::update_note);
        route.delete("/notes/{note}", h::delete_note);

        route.get(path(quest::QUESTS_PATH), h::quests);
        route.get(path(quest::CHESTS_PATH), h::chests);
        route.post("/chests/{chest}/open", h::open_chest);
        route.get(path(quest::CREATURES_PATH), h::creatures);
        route.put(path(quest::COMPANION_PATH), h::set_companion);

        route.get(path(boost::BOOSTS_PATH), h::boosts);
        route.post(path(boost::BOOST_PREVIEW_PATH), h::preview_boost);
        route.post(path(boost::BOOST_USE_PATH), h::use_boost);

        route.get(path(house::HOUSE_PATH), h::house);
        route.put(path(house::HOUSE_PATH), h::set_house);
        route.post(path(house::HOUSE_CRAFT_PATH), h::craft);
        route.get("/houses/{user}", h::visit_house);
        route.get(path(world::WORLD_POCKET_PATH), h::pocket);
        route.post(path(world::WORLD_GATHER_PATH), h::gather);
        route.get(path(battle::DUNGEONS_PATH), h::dungeons);
        route.post(path(battle::BATTLES_PATH), h::start_battle);
        route.get("/battles/{battle}", h::battle);
        route.post("/battles/{battle}/turn", h::battle_turn);
        route.post("/battles/{battle}/flee", h::flee_battle);

        route.get(path(avatar::AVATAR_PATH), h::avatar);
        route.put(path(avatar::AVATAR_LOOK_PATH), h::set_avatar_look);
        route.put(path(avatar::AVATAR_WORN_PATH), h::set_avatar_worn);

        route.get(path(calendar::CALENDAR_PATH), h::calendar_entries);
        route.post(path(calendar::CALENDAR_PATH), h::create_entry);
        route.put("/calendar/{entry}", h::update_entry);
        route.delete("/calendar/{entry}", h::delete_entry);
    });
}
