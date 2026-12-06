// Invite links. The token follows as the fragment, which a browser never sends
// to a server, so it is in no server's log. Port of `token_of` in
// crates/core/src/households.rs.

const MAX_TOKEN_CHARS = 128;

function tokenAfter(link: string, address: string): string | null {
  const [path, token] = splitOnce(link.trim(), '#');
  if (token === null) return null;
  const trimmed = path.endsWith('/') ? path.slice(0, -1) : path;
  const matches = trimmed.endsWith(address) || trimmed === `household:/${address}` || trimmed === `household:/${address}`;
  const plausible = token.length >= 1 && token.length <= MAX_TOKEN_CHARS && /^[A-Za-z0-9]+$/.test(token);
  return matches && plausible ? token : null;
}

function splitOnce(text: string, sep: string): [string, string | null] {
  const i = text.indexOf(sep);
  return i < 0 ? [text, null] : [text.slice(0, i), text.slice(i + sep.length)];
}

/** The token of a household invite link: the server's address, the app's, or only the path. */
export const householdToken = (link: string): string | null => tokenAfter(link, '/join');

/** The token of a link that lets a new person create an account. */
export const accountToken = (link: string): string | null => tokenAfter(link, '/invite');

export const householdLink = (base: string, token: string): string => `${base}/join#${token}`;
export const accountLink = (base: string, token: string): string => `${base}/invite#${token}`;
