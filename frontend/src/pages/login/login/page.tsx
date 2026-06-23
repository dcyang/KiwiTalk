import { useTransContext } from '@jellybrick/solid-i18next';

import { Button } from '@/ui-common/button';
import { Input } from '@/ui-common/input';

import * as styles from './page.css';

import IconUser from '@/assets/icons/user.svg';
import IconKey from '../_assets/icons/key.svg';
import { createEffect, createSignal, useContext } from 'solid-js';
import { loginWithResult } from '@/api';
import { useNavigate } from '@solidjs/router';
import { ErrorTip } from '../_components/error-tip';
import { RefreshLoginContext } from '../../login-refresh';
import { LoginCredentialsContext } from '../_credentials';

export const LoginContentPage = () => {
  const [t] = useTransContext();
  const navigate = useNavigate();
  const refreshLoginState = useContext(RefreshLoginContext);
  const loginCredentials = useContext(LoginCredentialsContext);

  let loginInput: HTMLInputElement | null = null;
  let passwordInput: HTMLInputElement | null = null;

  const [error, setError] = createSignal<string | null>(null);
  const [forced, setForced] = createSignal(false);

  createEffect((prevTimeout: number | undefined) => {
    if (typeof error() === 'string') {
      if (prevTimeout !== undefined) clearTimeout(prevTimeout);

      const timeout = window.setTimeout(() => {
        setError(null);
      }, 5000);

      return timeout;
    }
  });

  const onLogin = async (event: Event) => {
    event.preventDefault();

    if (!loginInput?.value || !passwordInput?.value) {
      setError(t(`login.reason.required_id_password`));
      return;
    }

    const result = await loginWithResult({
      email: loginInput.value,
      password: passwordInput.value,
      saveEmail: true, // input.saveId,
      autoLogin: false, // input.autoLogin,
    }, forced());

    if (result.type === 'Success') {
      refreshLoginState();
      navigate('/');
    } else if (result.type === 'NeedRegister') {
      loginCredentials?.setCredentials({
        email: loginInput.value,
        password: passwordInput.value,
      });
      navigate('../device-register');
    } else {
      if (result.forced) setForced(true);

      setError(t(result.key, { detail: result.detail }));
    }
  };

  return (
    <form class={styles.loginForm} onSubmit={onLogin}>
      <ErrorTip message={error()} />
      <Input
        ref={(element) => loginInput = element}
        icon={<IconUser />}
        placeholder={t('login.id_placeholder')}
      />
      <Input
        ref={(element) => passwordInput = element}
        type={'password'}
        icon={<IconKey />}
        placeholder={t('login.password_placeholder')}
      />
      <Button>
        {t('login.login')}
      </Button>
    </form>
  );
};
