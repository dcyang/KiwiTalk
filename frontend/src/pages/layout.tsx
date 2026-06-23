import {
  ParentProps,
  createResource,
  createEffect,
  on,
  onCleanup,
} from 'solid-js';
import { HashRouter, useNavigate } from '@solidjs/router';
import { Transition } from 'solid-transition-group';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useTransContext } from '@jellybrick/solid-i18next';

import { logon } from '@/api/api';
import { I18nProvider } from '@/features/i18n';
import { ConfigProvider, useConfig } from '@/features/config';
import { classes, themeRoot } from '@/features/theme';

import { WindowControls } from './_components/window-controls';
import { RefreshLoginContext } from './login-refresh';

import * as styles from './layout.css';
import { saveWindowState, StateFlags } from '@tauri-apps/plugin-window-state';

export const Provider = (props: ParentProps) => (
  <I18nProvider>
    <ConfigProvider>
      {props.children}
    </ConfigProvider>
  </I18nProvider>
);

/**
 * The router `root`: renders the window chrome around the matched route and
 * owns the global login state (redirecting to `/main` or `/login`). In
 * `@solidjs/router` v0.13 the matched route is provided via `props.children`
 * (the v0.10 `<Outlet />` was removed).
 */
const RootShell = (props: ParentProps) => {
  const appWindow = getCurrentWindow();

  const [isFocused, { mutate: mutateIsFocused }] = createResource(
    () => appWindow.isFocused(),
  );

  const [unlisten] = createResource(
    () => appWindow.onFocusChanged(({ payload: focused }) => mutateIsFocused(focused)),
  );

  const onMinimize = () => appWindow.minimize();
  const onMaximize = () => appWindow.toggleMaximize();
  const onClose = async () => {
    await saveWindowState(StateFlags.ALL);
    await appWindow.close();
  };

  onCleanup(() => unlisten()?.());

  const [, { changeLanguage }] = useTransContext();
  const [config] = useConfig();
  const navigate = useNavigate();

  const [isLogin, { refetch }] = createResource(async () => {
    if (await logon()) return true;

    // TODO: implement auto login
    return false;
  });

  createEffect(on(config, (config) => {
    if (!config) return;

    if (config.global.locale.type === 'Auto') {
      changeLanguage(config.deviceLocale);
    } else {
      changeLanguage(config.global.locale.value);
    }
  }));

  createEffect(() => {
    if (isLogin() !== undefined) {
      if (isLogin()) navigate('/main');
      else navigate('/login', { state: { error: isLogin.error } });
    }
  });

  return (
    <RefreshLoginContext.Provider value={refetch}>
      <div
        classList={{
          [themeRoot]: true,
          [styles.container]: true,
        }}
      >
        <WindowControls
          isActive={isFocused()}
          onMinimize={onMinimize}
          onMaximize={onMaximize}
          onClose={onClose}
        />
        <Transition appear mode={'outin'} {...classes.transition.scale}>
          {props.children}
        </Transition>
      </div>
    </RefreshLoginContext.Provider>
  );
};

export const Layout = (props: ParentProps) => (
  <Provider>
    <HashRouter root={RootShell}>
      {props.children}
    </HashRouter>
  </Provider>
);
