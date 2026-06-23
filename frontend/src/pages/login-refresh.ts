import { createContext } from 'solid-js';

/**
 * Provides a callback that re-evaluates the global login state.
 *
 * Replaces the `@solidjs/router` v0.10 `data`/`useRouteData` mechanism, which
 * was removed in v0.13. The root layout supplies the login resource's `refetch`.
 */
export const RefreshLoginContext = createContext<() => void>(() => {});
