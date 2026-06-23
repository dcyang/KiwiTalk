import { invoke } from '@tauri-apps/api/core';

import { ChannelListItem, ClientStatus, KiwiTalkEvent } from '../_types';

export function created(): Promise<boolean> {
  return invoke('created');
}

export function create(status: ClientStatus): Promise<number> {
  return invoke('create', { status });
}

export function destroy(): Promise<void> {
  return invoke('destroy');
}

export function nextEvent(): Promise<KiwiTalkEvent | null> {
  return invoke('next_event');
}

export function getChannelList(): Promise<[string, ChannelListItem][]> {
  return invoke('channel_list');
}

export async function* createMainEventStream(): AsyncGenerator<KiwiTalkEvent> {
  let event: KiwiTalkEvent | null;

  while ((event = await nextEvent())) {
    yield event;
  }
}
