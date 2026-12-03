//! Which screen is shown, and the rules for addresses that open one. No I/O
//! happens here.

use crate::households::JOIN_ADDRESS;
use crate::invite::{INVITE_ADDRESS, Joining};
use crate::view::{Destination, HomeSection, ViewModel};

const START_ADDRESS: &str = "/";
const ADMIN_ADDRESS: &str = "/admin";

#[derive(Debug, Default)]
pub(crate) struct Navigation {
    /// The screen asked for. The admin page is shown only to the admin.
    destination: Destination,
    /// The page of the Home area that is open; `None` is the overview.
    home_section: Option<HomeSection>,
    /// The screen to show instead of the admin page, and to return to from it.
    before_admin: Destination,
    /// The address opened last names no screen.
    unknown_address: bool,
    /// The invite link that is open, shown instead of the screen.
    pub joining: Option<Joining>,
}

impl Navigation {
    pub fn go(&mut self, to: Destination) {
        if to == Destination::Admin && self.destination != Destination::Admin {
            self.before_admin = self.destination;
        }
        self.destination = to;
        self.home_section = None;
        self.unknown_address = false;
        self.joining = None;
    }

    /// Opens a page of the Home area, or its overview. Shows Home first if
    /// another screen is open.
    pub fn open_home_section(&mut self, section: Option<HomeSection>) {
        self.go(Destination::Home);
        self.home_section = section;
    }

    /// Follows the path of an address, such as one typed into a browser, with
    /// its fragment if it has one.
    pub fn open(&mut self, address: &str) {
        let (path, fragment) = address.split_once('#').unwrap_or((address, ""));
        self.joining = None;
        match path.strip_suffix('/').unwrap_or(path) {
            "" | "/index.html" => {
                if self.wants_admin() {
                    self.destination = self.before_admin;
                }
                self.unknown_address = false;
            }
            ADMIN_ADDRESS => self.go(Destination::Admin),
            // The invite itself is not a screen of this kind: the actor keeps
            // it until it is answered.
            JOIN_ADDRESS => {
                if self.wants_admin() {
                    self.destination = self.before_admin;
                }
                self.unknown_address = false;
            }
            INVITE_ADDRESS => {
                if self.wants_admin() {
                    self.destination = self.before_admin;
                }
                self.unknown_address = false;
                self.joining = Some(Joining::new(fragment));
            }
            _ => self.unknown_address = true,
        }
    }

    pub fn destination(&self) -> Destination {
        self.destination
    }

    pub fn wants_admin(&self) -> bool {
        self.destination == Destination::Admin
    }

    /// Returns to the first screen; an open invite link stays open. With `keep_admin` the request for the
    /// admin page stays, so that whoever opened its address and turns out to
    /// be signed out learns nothing about it.
    pub fn reset(&mut self, keep_admin: bool) {
        self.destination = if keep_admin {
            Destination::Admin
        } else {
            Destination::default()
        };
        self.before_admin = Destination::default();
        self.home_section = None;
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
        vm.home_section = self.home_section;
        let address = if self.joining.is_some() {
            INVITE_ADDRESS
        } else if admin {
            ADMIN_ADDRESS
        } else {
            START_ADDRESS
        };
        address.clone_into(&mut vm.address);
    }
}
