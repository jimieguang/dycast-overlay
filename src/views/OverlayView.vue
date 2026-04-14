<template>
  <div :class="{ 'overlay-view': true, locked: overlayLocked }">
    <div class="overlay-surface">
      <div v-if="!overlayLocked" class="overlay-toolbar" @mousedown.left.prevent="startWindowDrag" @contextmenu.prevent>
        <div class="toolbar-title">
          <button type="button" class="dot-btn red" title="关闭悬浮窗" @click.stop="closeOverlay"></button>
          <button type="button" class="dot-btn yellow" title="隐藏悬浮窗" @click.stop="hideOverlay"></button>
          <button type="button" class="dot-btn green" title="锁定悬浮窗" @click.stop="toggleLock"></button>
          <label>{{ title }}</label>
        </div>
        <div class="toolbar-actions">
          <button type="button" class="toolbar-btn" @click="clearMessages">清空</button>
        </div>
      </div>

      <div class="overlay-status" @contextmenu.prevent>
        <span class="status-pill" :class="bridgeConnected ? 'online' : 'offline'">
          {{ bridgeConnected ? '本地桥接已连接' : '等待本地桥接' }}
        </span>
      </div>

      <div class="overlay-list theme-dark" @contextmenu.prevent>
        <DynamicScroller ref="listRef" :items="casts" :min-item-size="32" class="scroller">
          <template #default="{ item, active }">
            <DynamicScrollerItem
              :item="item"
              :active="active"
              :size-dependencies="[item.content, item.rtfContent]"
              :data-index="item.id">
              <CastItem
                :method="item.method"
                :user="item.user"
                :to-user="item.toUser"
                :gift="item.gift"
                :content="item.content"
                :rtf-content="item.rtfContent" />
            </DynamicScrollerItem>
          </template>
        </DynamicScroller>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import CastItem from '@/components/CastItem.vue';
import type { DyMessage } from '@/core/dycast';
import { DEFAULT_LOCAL_RELAY_URL, DEFAULT_OVERLAY_LOCKED, DEFAULT_OVERLAY_TITLE } from '@/utils/overlayDefaults';
import { onBeforeUnmount, onMounted, ref } from 'vue';

type TauriListen = (event: string, handler: (payload: { payload?: unknown }) => void) => Promise<() => void>;
type TauriInvoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

const title = DEFAULT_OVERLAY_TITLE;
const overlayLocked = ref(DEFAULT_OVERLAY_LOCKED);
const bridgeConnected = ref(false);
const casts = ref<DyMessage[]>([]);
const listRef = ref();

let socket: WebSocket | undefined;
let disposeLockEvent: (() => void) | undefined;

function appendMessages(msgs: DyMessage[]) {
  if (!msgs.length) return;
  casts.value.push(...msgs);
  if (casts.value.length > 500) {
    casts.value.splice(0, casts.value.length - 500);
  }
  requestAnimationFrame(() => {
    listRef.value?.scrollToBottom?.();
  });
}

function handlePayload(data: string) {
  try {
    const parsed = JSON.parse(data);
    if (Array.isArray(parsed)) {
      appendMessages(parsed.filter(item => item && typeof item === 'object'));
    }
  } catch {}
}

function connectBridge() {
  if (socket && socket.readyState <= WebSocket.OPEN) return;
  try {
    socket = new WebSocket(DEFAULT_LOCAL_RELAY_URL);
    socket.addEventListener('open', () => {
      bridgeConnected.value = true;
    });
    socket.addEventListener('message', ev => {
      if (typeof ev.data === 'string') handlePayload(ev.data);
    });
    socket.addEventListener('close', () => {
      bridgeConnected.value = false;
      socket = undefined;
      window.setTimeout(() => {
        connectBridge();
      }, 1500);
    });
    socket.addEventListener('error', () => {
      bridgeConnected.value = false;
    });
  } catch {
    bridgeConnected.value = false;
  }
}

function clearMessages() {
  casts.value = [];
}

async function getTauriCore() {
  if (!('__TAURI_INTERNALS__' in window)) return null;
  try {
    const [{ invoke }, { listen }, { getCurrentWindow }] = await Promise.all([
      import('@tauri-apps/api/core'),
      import('@tauri-apps/api/event'),
      import('@tauri-apps/api/window')
    ]);
    return {
      invoke: invoke as TauriInvoke,
      listen: listen as TauriListen,
      getCurrentWindow
    };
  } catch (err) {
    console.warn('overlay tauri api unavailable', err);
    return null;
  }
}

async function startWindowDrag(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  if (target?.closest('button')) return;
  const tauri = await getTauriCore();
  if (!tauri) {
    console.warn('overlay drag skipped because tauri api is unavailable');
    return;
  }
  try {
    await tauri.getCurrentWindow().startDragging();
  } catch (err) {
    console.warn('overlay drag failed', err);
  }
}

async function toggleLock() {
  const next = !overlayLocked.value;
  const tauri = await getTauriCore();
  if (!tauri) {
    overlayLocked.value = next;
    return;
  }
  await tauri.invoke('set_overlay_locked', { locked: next });
}

async function hideOverlay() {
  const tauri = await getTauriCore();
  if (!tauri) return;
  try {
    await tauri.invoke('hide_overlay_window');
  } catch (err) {
    console.warn('overlay hide failed', err);
  }
}

async function closeOverlay() {
  const tauri = await getTauriCore();
  if (!tauri) return;
  try {
    await tauri.invoke('close_overlay_window');
  } catch (err) {
    console.warn('overlay close failed', err);
  }
}

onMounted(async () => {
  connectBridge();

  const tauri = await getTauriCore();
  if (!tauri) return;

  disposeLockEvent = await tauri.listen('overlay-lock-changed', event => {
    overlayLocked.value = !!event.payload;
  });

  try {
    const current = await tauri.invoke('get_overlay_locked');
    overlayLocked.value = !!current;
  } catch {}
});

onBeforeUnmount(() => {
  if (socket) socket.close();
  if (disposeLockEvent) disposeLockEvent();
});
</script>

<style lang="scss" scoped>
$panelBg: rgba(38, 38, 38, 0.78);
$panelBd: rgba(255, 255, 255, 0.18);
$toolbarBg: rgba(54, 54, 54, 0.92);
$toolbarText: #d8e5ed;
$shadowB2: rgba(0, 0, 0, 0.2);
$shadowB12: rgba(0, 0, 0, 0.12);
$shadowW6: rgba(255, 255, 255, 0.6);
$statusBg: rgba(0, 0, 0, 0.3);
$online: #68be8d;
$offline: #e95464;
$redCirBg: #ff6157;
$yellowCirBg: #ffc12f;
$greenCirBg: #2acb42;

.overlay-view {
  width: 100%;
  height: 100%;
  background: transparent;
  padding: 6px;
  box-sizing: border-box;
  &.locked {
    .overlay-surface {
      border-color: transparent;
      box-shadow: none;
    }
  }
}

.overlay-surface {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  box-sizing: border-box;
  overflow: hidden;
  border-radius: 14px;
  background-color: $panelBg;
  border: 1px solid $panelBd;
  box-shadow:
    0px 6px 10px 0px $shadowB2,
    0px 3px 6px 0px $shadowB12,
    inset 0px 0.5px 0.5px 0px $shadowW6;
  backdrop-filter: blur(6px);
}

.overlay-toolbar {
  height: 44px;
  flex-shrink: 0;
  background: $toolbarBg;
  color: $toolbarText;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 12px;
  box-sizing: border-box;
  gap: 12px;
}

.toolbar-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-family: 'mkwxy';
  min-width: 0;
  label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
}

.dot-btn {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 0;
  padding: 0;
  cursor: pointer;
  transition: transform 0.15s ease, opacity 0.15s ease;
  &:hover {
    transform: scale(1.08);
    opacity: 0.95;
  }
  &.red {
    background: $redCirBg;
  }
  &.yellow {
    background: $yellowCirBg;
  }
  &.green {
    background: $greenCirBg;
  }
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.toolbar-btn {
  border: 0;
  background: rgba(255, 255, 255, 0.1);
  color: #fff;
  border-radius: 999px;
  padding: 6px 12px;
  font-family: 'mkwxy';
  cursor: pointer;
  transition: opacity 0.2s ease;
  &:hover {
    opacity: 0.9;
  }
}

.overlay-status {
  padding: 10px 12px 0;
}

.status-pill {
  display: inline-flex;
  align-items: center;
  font-family: 'mkwxy';
  font-size: 13px;
  border-radius: 999px;
  padding: 4px 10px;
  background: $statusBg;
  color: #fff;
  &.online {
    color: $online;
  }
  &.offline {
    color: $offline;
  }
}

.overlay-list {
  min-height: 0;
  flex: 1;
  padding: 12px;
  box-sizing: border-box;
  .scroller {
    width: 100%;
    height: 100%;
    &::-webkit-scrollbar {
      width: 5px;
    }
    &::-webkit-scrollbar-thumb {
      background: #3f3f3f;
      border-radius: 2.5px;
    }
    &::-webkit-scrollbar-track {
      background: rgba(61, 61, 61, 0.5);
      border-radius: 2.5px;
    }
  }
}
</style>
