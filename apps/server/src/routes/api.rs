//! The REST API. Paths come from `protocol`, which spells out the `/api`
//! prefix, so the application's API prefix is empty.

use laravel::http::middleware::{LimitBody, Throttle};
use laravel::routing::Router;
use protocol::{calendar, contact, household, note, profile, rest, task};

use crate::config::ApiLimits;
use crate::http::handlers as h;
use crate::http::middleware::authenticate;

pub fn routes(route: &mut Router, limits: &ApiLimits) {
    // Guessing passwords or invites and creating accounts get a tighter limit.
    route
        .middleware(Throttle::per_minute(limits.sign_ins_per_minute).bucket("sign-in"))
        .group(|route| {
            route.post(rest::LOGIN_PATH, h::login);
            route.post(rest::REGISTER_PATH, h::register);
            route.post(rest::INVITE_CHECK_PATH, h::check_invite);
            route.post(household::INVITE_CHECK_PATH, h::preview_household_invite);
        });

    // Not behind `authenticate`: a caller who is not the admin must get the
    // answer for a path that does not exist, signed in or not.
    route.get(rest::SETTINGS_PATH, h::settings);
    route.put(rest::SETTINGS_PATH, h::update_settings);
    route.get(rest::INVITES_PATH, h::invites);
    route.post(rest::INVITES_PATH, h::create_invite);
    route.delete("/api/admin/invites/{invite}", h::cancel_invite);

    route.middleware(authenticate).group(|route| {
        route.get(rest::SESSION_PATH, h::session);
        route.get(rest::CHANNELS_PATH, h::channels);
        route.post(rest::LOGOUT_PATH, h::logout);
        route.post(rest::PASSWORD_PATH, h::change_password);
        route.get("/api/channels/{channel}/messages", h::history);
        route.post("/api/channels/{channel}/messages", h::send_message);

        route.get(profile::PROFILE_PATH, h::read_profile);
        route.post(profile::PROFILE_PATH, h::update_profile);
        // Room for the largest picture in base64 and the JSON around it.
        route.middleware(LimitBody::megabytes(8)).group(|route| {
            route.get(profile::PICTURE_PATH, h::picture);
            route.put(profile::PICTURE_PATH, h::set_picture);
            route.delete(profile::PICTURE_PATH, h::remove_picture);
        });

        route.get(household::HOUSEHOLDS_PATH, h::households);
        route.post(household::HOUSEHOLDS_PATH, h::create_household);
        route.post(household::INVITE_ACCEPT_PATH, h::accept_household_invite);
        route.get("/api/households/{household}", h::read_household);
        route.delete(
            "/api/households/{household}/members/{user}",
            h::remove_member,
        );
        route.post(
            "/api/households/{household}/invites",
            h::create_household_invite,
        );
        route.delete(
            "/api/households/{household}/invites/{invite}",
            h::cancel_household_invite,
        );

        route.get(contact::CONTACTS_PATH, h::contacts);
        route.post(contact::CONTACTS_PATH, h::create_contact);
        route.put("/api/contacts/{contact}", h::update_contact);
        route.delete("/api/contacts/{contact}", h::delete_contact);

        route.get(task::TASKS_PATH, h::tasks);
        route.post(task::TASKS_PATH, h::create_task);
        route.put("/api/tasks/{task}", h::set_task_done);
        route.delete("/api/tasks/{task}", h::delete_task);
        route.put("/api/tasks/{task}/edit", h::update_task);
        route.post("/api/tasks/{task}/check", h::check_task);

        route.get(note::NOTES_PATH, h::notes);
        route.post(note::NOTES_PATH, h::create_note);
        route.put("/api/notes/{note}", h::update_note);
        route.delete("/api/notes/{note}", h::delete_note);

        route.get(calendar::CALENDAR_PATH, h::calendar_entries);
        route.post(calendar::CALENDAR_PATH, h::create_entry);
        route.put("/api/calendar/{entry}", h::update_entry);
        route.delete("/api/calendar/{entry}", h::delete_entry);
    });
}
