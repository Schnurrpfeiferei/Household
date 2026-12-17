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
