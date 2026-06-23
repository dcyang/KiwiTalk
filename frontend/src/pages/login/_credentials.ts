import { Accessor, Setter, createContext } from 'solid-js';

export type LoginCredentials = { email: string; password: string };

/**
 * Carries the in-flight login email/password from the login forms to the
 * device-registration step.
 *
 * Provided by `LoginBasePage` (which stays mounted across the `/login/*`
 * sub-routes), so it survives navigation between the login form and
 * `/login/device-register` — unlike `@solidjs/router` history `state`, which
 * was not reliably preserved across these hash navigations.
 */
export const LoginCredentialsContext = createContext<{
  credentials: Accessor<LoginCredentials | null>;
  setCredentials: Setter<LoginCredentials | null>;
}>();
