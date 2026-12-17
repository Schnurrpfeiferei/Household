export interface Point {
    label: string;
    value: number;
}

export interface Paged {
    total: number;
    page: number;
    per_page: number;
}

export interface Flash {
    error?: string;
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

export interface Catalog {
    species: string[];
    chests: string[];
    pieces: string[];
}

export interface Overview {
    days: number;
    servers: number;
    verified: number;
    ranked: number;
    banned: number;
    players: number;
    sharing: number;
    new_servers: Point[];
    new_players: Point[];
    duels: Point[];
    raid_hits: Point[];
    players_per_server: Point[];
}

export interface PlayerRow {
    id: number;
    name: string;
    friend_code: string;
    server: string;
    shares_stats: boolean;
    rating: number | null;
    duels: number;
    joined_at_ms: number;
}

export interface PlayerPage extends Paged {
    players: PlayerRow[];
}
