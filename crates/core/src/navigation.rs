//! Which screen is shown, and the rules for addresses that open one. No I/O
//! happens here.

use crate::view::{Destination, ViewModel};

const START_ADDRESS: &str = "/";
const ADMIN_ADDRESS: &str = "/admin";

#[derive(Debug, Default)]
pub(crate) struct Navigation {
    /// The screen asked for. The admin page is shown only to the admin.
    destination: Destination,
    /// The screen to show instead of the admin page, and to return to from it.
    before_admin: Destination,
    /// The address opened last names no screen.
    unknown_address: bool,
}

impl Navigation {
    pub fn go(&mut self, to: Destination) {
        if to == Destination::Admin && self.destination != Destination::Admin {
            self.before_admin = self.destination;
        }
        self.destination = to;
        self.unknown_address = false;
    }

    /// Follows the path of an address, such as one typed into a browser.
    pub fn open(&mut self, path: &str) {
        match path.strip_suffix('/').unwrap_or(path) {
            "" | "/index.html" => {
                if self.wants_admin() {
                    self.destination = self.before_admin;
                }
                self.unknown_address = false;
            }
            ADMIN_ADDRESS => self.go(Destination::Admin),
            _ => self.unknown_address = true,
        }
    }

    pub fn destination(&self) -> Destination {
        self.destination
    }

    pub fn wants_admin(&self) -> bool {
        self.destination == Destination::Admin
    }

    /// Returns to the first screen. With `keep_admin` the request for the
    /// admin page stays, so that whoever opened its address and turns out to
    /// be signed out learns nothing about it.
    pub fn reset(&mut self, keep_admin: bool) {
        self.destination = if keep_admin {
            Destination::Admin
        } else {
            Destination::default()
        };
        self.before_admin = Destination::default();
    }

    /// Fills the screen part of a view model. `is_admin` is `None` while the
    /// server has not said.
    pub fn render(&self, signed_in: bool, is_admin: Option<bool>, vm: &mut ViewModel) {
        let admin = self.wants_admin();
        // For anyone who may not see it, the admin page does not exist.
        vm.not_found = self.unknown_address || admin && (!signed_in || is_admin == Some(false));
        vm.destination = if admin && is_admin != Some(true) {
            self.before_admin
        } else {
            self.destination
        };
        let address = if admin { ADMIN_ADDRESS } else { START_ADDRESS };
        address.clone_into(&mut vm.address);
    }
}
