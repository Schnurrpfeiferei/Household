//! The state of the admin page, which only the web app draws. No I/O happens
//! here, and nothing here grants anything: the server checks every request.

use i18n::Texts;
use protocol::rest::ServerSettings;

use crate::invite::Invites;
use crate::profile::Device;
use crate::view::AdminView;

#[derive(Debug, Default)]
pub(crate) struct Admin {
    /// The server's word on whether the signed-in account is the admin;
    /// `None` until it has said.
    pub is_admin: Option<bool>,
    /// As the server last reported them.
    pub settings: Option<ServerSettings>,
    pub loading: bool,
    pub saving: bool,
    pub invites: Invites,
}

impl Admin {
    /// Whether the settings are missing and nothing is on its way.
    pub fn wants_settings(&self) -> bool {
        self.is_admin == Some(true) && self.settings.is_none() && !self.loading && !self.saving
    }

    /// Drops what may be out of date, so that it is fetched again.
    pub fn forget_settings(&mut self) {
        if !self.saving {
            self.settings = None;
        }
        self.invites.fresh = false;
    }

    /// `None` for everyone but the admin.
    pub fn view(&self, device: &Device, texts: &Texts) -> Option<AdminView> {
        (self.is_admin == Some(true)).then(|| AdminView {
            registration: self.settings.as_ref().map(|s| s.registration),
            loading: self.loading,
            saving: self.saving,
            invites: self.invites.view(device, texts),
        })
    }
}
