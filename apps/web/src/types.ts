// The JSON that crosses the wasm boundary. It mirrors `Event` and `ViewModel`
// in crates/core; the core test `json_shape_matches_the_web_types` pins them.

export type ConnectionState =
  | { kind: "logged_out" }
  | { kind: "signing_in" }
  | { kind: "connecting" }
  | { kind: "online" }
  | { kind: "reconnecting"; attempt: number }
  | { kind: "offline" }
  | { kind: "update_required" };

export interface UserRow {
  id: number;
  name: string;
}

export interface ChannelRow {
  id: number;
  name: string;
  selected: boolean;
  unread: number;
}

export type DeliveryStatus = "sent" | "sending" | "failed";

export interface MessageRow {
  key: string;
  author: string;
  text: string;
  sent_at_ms: number;
  mine: boolean;
  status: DeliveryStatus;
  seq: number | null;
}

export type Destination =
  | "today"
  | "kitchen"
  | "money"
  | "home"
  | "settings"
  | "profile"
  | "appearance"
  | "admin"
  | "household"
  | "about";

export type Appearance = "system" | "light" | "dark";

export type Language = "en" | "de" | "es" | "fr" | "it";

export type RegistrationMode = "open" | "invite";

export interface AdminView {
  registration: RegistrationMode | null;
  loading: boolean;
  saving: boolean;
  invites: InvitesView;
}

export interface InvitesView {
  list: { id: number; created: string; expires: string; cancel_label: string }[] | null;
  loading: boolean;
  creating: boolean;
  cancelling: number | null;
  new_link: string | null;
  validity: { days: number; label: string; is_default: boolean }[];
}

export interface AvatarView {
  initials: string;
  tone: number;
}

export interface SpaceChoice {
  id: number | null;
  name: string;
  selected: boolean;
  avatars: AvatarView[];
  more: number;
}

export interface MemberRow {
  id: number;
  name: string;
  role: string;
  you: boolean;
  can_remove: boolean;
  remove_label: string;
}

export interface HouseholdView {
  id: number;
  name: string;
  role: string;
  members: MemberRow[] | null;
  loading: boolean;
  invites: InvitesView | null;
  share_link: string | null;
  can_leave: boolean;
  leave_note: string | null;
  removing: number | null;
  confirm: { title: string; note: string; action: string } | null;
}

export interface SpacesView {
  spaces: SpaceChoice[];
  current: string;
  loading: boolean;
  creating: boolean;
  name_error: string | null;
  form_revision: number;
  notice: string | null;
  household: HouseholdView | null;
}

export interface JoinView {
  step: "checking" | "offer" | "sign_in" | "joining" | "unchecked" | "refused";
  title: string;
  note: string;
  dismiss_label: string;
  app_link: string | null;
}

export interface InviteView {
  step: "checking" | "register" | "signed_in" | "refused";
  note: string;
}

export type OnboardingStep = "welcome" | "handle" | "name" | "region" | "picture" | "birthday" | "done";

export interface OnboardingView {
  step: OnboardingStep;
  number: number;
  total: number;
  can_skip: boolean;
}

export type RegionSetting = "language" | "format" | "currency" | "first_weekday";

export interface SettingView {
  options: { value: string; label: string }[];
  selected: string;
  from_device: boolean;
}

export interface ProfileView {
  handle: string;
  first_name: string;
  middle_name: string;
  surname: string;
  birthday: string;
  revision: number;
  initials: string;
  has_picture: boolean;
  picture_revision: number;
  saving: boolean;
  uploading: boolean;
  errors: {
    handle: string | null;
    first_name: string | null;
    middle_name: string | null;
    surname: string | null;
    birthday: string | null;
    picture: string | null;
  };
  region: Record<RegionSetting, SettingView>;
}

export interface TaskRow {
  id: string;
  title: string;
  note: string | null;
  due: string | null;
  due_text: string | null;
  overdue: boolean;
  done: boolean;
  waiting: boolean;
  assignee: string | null;
  space: string;
  toggle_label: string;
}

export type RepeatKind = "chore" | "maintenance" | "plant" | "pet";

export interface RoutineRow {
  id: string;
  title: string;
  note: string | null;
  kind: RepeatKind;
  kind_label: string;
  every_days: number;
  every_text: string;
  due: string | null;
  due_now: boolean;
  late_days: number;
  status_text: string;
  checked_text: string;
  can_undo: boolean;
  waiting: boolean;
  space: string;
  check_label: string;
  undo_label: string;
  edit_label: string;
  delete_label: string;
}

export interface AssigneeChoice {
  id: number;
  name: string;
}

export interface SyncView {
  offline: boolean;
  waiting: number;
  text: string;
}

export interface TasksView {
  home: TaskRow[];
  today: TaskRow[];
  routines: RoutineRow[];
  routines_today: RoutineRow[];
  routine_filter: RepeatKind | null;
  assignees: AssigneeChoice[];
  sync: SyncView;
}

export interface ContactRow {
  id: string;
  name: string;
  role: string | null;
  phone: string | null;
  email: string | null;
  note: string | null;
  call_link: string | null;
  email_link: string | null;
  waiting: boolean;
  call_label: string;
  email_label: string;
  edit_label: string;
  delete_label: string;
}

export interface InventoryRow {
  id: string;
  name: string;
  place: string | null;
  quantity: number;
  note: string | null;
  waiting: boolean;
  edit_label: string;
  delete_label: string;
}

export interface InventoryView {
  rows: InventoryRow[];
  total: number;
  saved: number;
  sync: SyncView;
}

export interface ContactsView {
  rows: ContactRow[];
  total: number;
  saved: number;
  sync: SyncView;
}

export interface NoteRow {
  id: string;
  title: string | null;
  text: string | null;
  heading: string;
  snippet: string | null;
  created_text: string;
  waiting: boolean;
}

export interface NotesView {
  rows: NoteRow[];
  search: string;
  searching: boolean;
}

export interface EntryRow {
  id: string;
  title: string;
  color: string;
  color_name: string;
  day: string;
  day_text: string | null;
  owner: string;
  space: string;
  waiting: boolean;
}

export interface DayCell {
  day: string;
  number: string;
  in_month: boolean;
  today: boolean;
  selected: boolean;
  markers: string[];
  more: number;
  label: string;
}

export interface CalendarView {
  month: string;
  month_title: string;
  weekdays: string[];
  cells: DayCell[];
  on_today: boolean;
  selected: { day: string; title: string; entries: EntryRow[] } | null;
  today: EntryRow[];
  tomorrow: EntryRow[];
  colors: { id: string; name: string }[];
  spaces: { household: number | null; name: string }[];
  default_space: number | null;
  sync: SyncView;
}

export type HomeSection =
  | "tasks"
  | "contacts"
  | "inventory"
  | "notes"
  | "routines"
  | "calendar";

export interface HomeEntry {
  section: HomeSection;
  count: number | null;
}

export interface ViewModel {
  connection: ConnectionState;
  destination: Destination;
  /** The open page of the Home area; null shows the overview. */
  home_section: HomeSection | null;
  home_overview: HomeEntry[];
  // The categories of the settings menu, in order.
  settings_menu: Destination[];
  not_found: boolean;
  address: string;
  admin: AdminView | null;
  invite: InviteView | null;
  spaces: SpacesView | null;
  tasks: TasksView | null;
  contacts: ContactsView | null;
  contact_query: string;
  inventory: InventoryView | null;
  item_query: string;
  notes: NotesView | null;
  calendar: CalendarView | null;
  join: JoinView | null;
  appearance: Appearance;
  language: Language;
  format_locale: string;
  awaiting_profile: boolean;
  onboarding: OnboardingView | null;
  profile: ProfileView | null;
  status: string;
  me: UserRow | null;
  last_email: string;
  channels: ChannelRow[];
  selected_channel: number | null;
  messages: MessageRow[];
  has_older: boolean;
  has_newer: boolean;
  loading: boolean;
  draft: string;
  draft_revision: number;
  error: string | null;
  info: string | null;
  /** The news of a changed password, for under the password form. */
  password_info: string | null;
  changing_password: boolean;
}

export type Event =
  | { type: "init" }
  | { type: "login"; email: string; password: string }
  | { type: "register"; email: string; password: string }
  | { type: "logout" }
  | { type: "change_password"; current_password: string; new_password: string }
  | { type: "select_channel"; channel: number }
  | { type: "set_draft"; text: string }
  | { type: "send_message"; channel: number; text: string }
  | { type: "retry_message"; nonce: string }
  | { type: "discard_message"; nonce: string }
  | { type: "load_older" }
  | { type: "set_window"; skip_newest: number; limit: number }
  | { type: "foreground" }
  | { type: "background" }
  | { type: "dismiss_error" }
  | { type: "navigate"; to: Destination }
  | { type: "open_home_section"; section: HomeSection | null }
  | { type: "add_task"; title: string; note: string | null; due: string | null; assignee: number | null }
  | { type: "set_task_done"; id: string; done: boolean }
  | { type: "add_contact"; name: string; role: string | null; phone: string | null; email: string | null; note: string | null }
  | { type: "edit_contact"; id: string; name: string; role: string | null; phone: string | null; email: string | null; note: string | null }
  | { type: "delete_contact"; id: string }
  | { type: "set_contact_search"; query: string }
  | { type: "add_item"; name: string; place: string | null; quantity: number; note: string | null }
  | { type: "edit_item"; id: string; name: string; place: string | null; quantity: number; note: string | null }
  | { type: "delete_item"; id: string }
  | { type: "set_inventory_search"; query: string }
  | { type: "add_note"; title: string | null; text: string | null }
  | { type: "edit_note"; id: string; title: string | null; text: string | null }
  | { type: "delete_note"; id: string }
  | { type: "set_note_search"; query: string }
  | { type: "add_routine"; title: string; note: string | null; kind: RepeatKind; every_days: number }
  | { type: "check_routine"; id: string }
  | { type: "uncheck_routine"; id: string }
  | { type: "update_routine"; id: string; title: string; note: string | null; kind: RepeatKind; every_days: number }
  | { type: "delete_task"; id: string }
  | { type: "set_routine_filter"; kind: RepeatKind | null }
  | { type: "add_entry"; household: number | null; title: string; color: string; day: string }
  | { type: "edit_entry"; id: string; title: string; color: string; day: string }
  | { type: "delete_entry"; id: string }
  | { type: "calendar_month"; delta: number }
  | { type: "calendar_today" }
  | { type: "select_day"; day: string }
  | { type: "open_address"; path: string }
  | { type: "set_registration"; registration: RegistrationMode }
  | { type: "create_invite"; valid_days: number }
  | { type: "cancel_invite"; id: number }
  | { type: "dismiss_invite_link" }
  | { type: "open_invite_link"; link: string }
  | { type: "accept_invite" }
  | { type: "dismiss_invite" }
  | { type: "select_space"; household: number | null }
  | { type: "create_household"; name: string }
  | { type: "leave_household" }
  | { type: "remove_member"; user: number }
  | { type: "confirm_household" }
  | { type: "dismiss_confirm" }
  | { type: "create_household_invite"; valid_days: number }
  | { type: "cancel_household_invite"; id: number }
  | { type: "dismiss_household_invite_link" }
  | { type: "set_appearance"; appearance: Appearance }
  | { type: "set_device_languages"; languages: string[] }
  | { type: "set_device_region"; locale: string; utc_offset_minutes: number }
  | { type: "set_region"; setting: RegionSetting; value: string | null }
  | { type: "onboarding_next" }
  | { type: "onboarding_back" }
  | { type: "onboarding_skip" }
  | {
      type: "save_profile";
      handle?: string;
      first_name?: string;
      middle_name?: string;
      surname?: string;
      birthday?: string;
    }
  | { type: "upload_picture"; data: string }
  | { type: "remove_picture" };
