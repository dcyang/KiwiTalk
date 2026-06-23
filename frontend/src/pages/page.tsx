import { Navigate, Route } from '@solidjs/router';

import { LoginBasePage } from './login';
import { MainPage } from './main';
import { ChannelListPage } from './main/channel';
import { LoginContentPage } from './login/login';
import { LoginListPage } from './login/list';
import { DeviceRegisterPage } from './login/device-register/page';
import { LoginEndPage } from './login/end';
import { ChatPage } from './main/channel/chat';
import { FriendListPage } from './main/friend';

export const App = () => (
  <>
    <Route path={'/main'} component={MainPage}>
      <Route path={'/'} component={() => <Navigate href={'/main/chat'} />} />
      <Route path={'/chat'} component={ChannelListPage}>
        <Route path={'/:channelId?'} component={ChatPage} />
      </Route>
      <Route path={'/friends'} component={FriendListPage}>
        <Route path={'/'} component={ChatPage} />
      </Route>
      <Route path={'/*'} component={() => <div>TODO</div>} />
    </Route>
    <Route path={'/login'} component={LoginBasePage}>
      <Route path={'/'} component={LoginBasePage} />
      <Route path={'/list'} component={LoginListPage} />
      <Route path={'/login'} component={LoginContentPage} />
      <Route path={'/device-register'} component={DeviceRegisterPage} />
      <Route path={'/end'} component={LoginEndPage} />
    </Route>
  </>
);
