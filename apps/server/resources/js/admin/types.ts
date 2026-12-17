export interface Point {
    label: string;
    value: number;
}

export interface Overview {
    days: number;
    accounts: number;
    households: number;
    banned: number;
    open_invites: number;
    active_today: number;
    new_accounts: Point[];
    new_households: Point[];
    active_accounts: Point[];
    content: Point[];
    household_sizes: Point[];
    imports_done: Point[];
    imports_failed: Point[];
}

export interface AdminUser {
    id: number;
    name: string;
    is_admin: boolean;
    banned: boolean;
    created_ms: number;
    last_seen_ms: number | null;
    sessions: number;
    households: string[];
}

export interface Paged {
    total: number;
    page: number;
    per_page: number;
}

export interface AdminHousehold {
    id: number;
    name: string;
    created_ms: number;
    members: number;
    owners: string[];
    items: number;
}

export interface AdminMember {
    id: number;
    name: string;
    is_owner: boolean;
}

export type SecretStatus = 'not_set' | 'set' | 'unreadable';

export interface Invite {
    id: number;
    created_at_ms: number;
    expires_at_ms: number;
}

export interface AiPreset {
    provider: string;
    base_url?: string;
    model?: string;
    needs_key: boolean;
}

export interface AiJobState {
    job: string;
    settings: { provider: string; base_url?: string; model?: string };
    key: SecretStatus;
    ready: boolean;
}

export interface AiSettings {
    key_configured: boolean;
    presets: AiPreset[];
    jobs: AiJobState[];
}

export interface Secrets {
    key_configured: boolean;
    secrets: { name: string; status: SecretStatus }[];
}

export interface Flash {
    error?: string;
    invite_token?: string;
}

// ---- Online play through a Hub (#281 to #287) ----

export interface InstanceStatus {
    instance: number;
    domain: string;
    name: string;
    verified: boolean;
    probation_until_ms: number | null;
    ranked: boolean;
}

export interface HubConnection {
    connected: boolean;
    url: string | null;
    default_url: string;
    can_be_own_hub: boolean;
    status: InstanceStatus | null;
}

export interface HubInstance {
    id: number;
    domain: string;
    name: string;
    email: string;
    created_at_ms: number;
    verified_at_ms: number | null;
    probation_until_ms: number | null;
    banned: boolean;
    ban_reason: string | null;
    flags: number;
    local: boolean;
}

export type HubReward = {
    kind: 'chest' | 'piece';
    key: string;
};

export interface HubEvent {
    id: number;
    title: string;
    metric: 'tasks_done' | 'meals_cooked' | 'quests_done';
    goal: number;
    starts_on: string;
    ends_on: string;
    progress: number;
    reward: HubReward;
}

export interface HubRaid {
    id: number;
    title: string;
    species: string;
    level: number;
    health: number;
    remaining: number;
    starts_on: string;
    ends_on: string;
    reward: HubReward;
}
