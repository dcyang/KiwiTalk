import { Trans } from '@jellybrick/solid-i18next';
import { useContext } from 'solid-js';

import { Button } from '@/ui-common/button';

import * as styles from './page.css';
import { useNavigate } from '@solidjs/router';
import { loginWithResult } from '@/api';
import { LoginCredentialsContext } from '../_credentials';

export const LoginEndPage = () => {
  const navigate = useNavigate();
  const loginCredentials = useContext(LoginCredentialsContext);
  const input = () => loginCredentials?.credentials() ?? undefined;

  const onStart = async () => {
    const result = await loginWithResult({
      email: input()?.email ?? '',
      password: input()?.password ?? '',
      saveEmail: true,
      autoLogin: false,
    });

    if (result.type === 'Success') navigate('/main');
    else navigate('/login');
  };

  return (
    <div class={styles.container}>
      <h1 class={styles.title}>
        <Trans key={'login.end_caption_title'} />
      </h1>
      <span class={styles.subtitle}>
        <Trans key={'login.end_caption_subtitle'} />
      </span>
      <Button onClick={onStart}>
        <Trans key={'login.start'} />
      </Button>
    </div>
  );
};
