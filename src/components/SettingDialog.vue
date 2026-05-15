<script setup lang="ts">
import { ref, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void;
}>();

const autoStart = ref(false);
const autoReconnect = ref(true);
const interval = ref(15);
const minimizeToTray = ref(true);

async function loadSettings() {
  try {
    const settings = await invoke<{
      auto_start: boolean;
      auto_reconnect: boolean;
      interval: number;
      minimize_to_tray: boolean;
    }>('load_settings');
    autoStart.value = settings.auto_start;
    autoReconnect.value = settings.auto_reconnect;
    interval.value = settings.interval;
    minimizeToTray.value = settings.minimize_to_tray;
  } catch (e) {
    console.error('Failed to load settings:', e);
  }
}

async function saveSettings() {
  try {
    await invoke('save_settings', {
      settings: {
        auto_start: autoStart.value,
        auto_reconnect: autoReconnect.value,
        interval: interval.value,
        minimize_to_tray: minimizeToTray.value,
      },
    });
  } catch (e) {
    console.error('Failed to save settings:', e);
  }
}

watch(
  () => props.open,
  (val) => {
    if (val) loadSettings();
  }
);

// 限制 interval 在 [5, 300]，过滤掉非数字 / 空值
watch(interval, (val) => {
  if (typeof val !== 'number' || !Number.isFinite(val)) {
    interval.value = 15;
  } else if (val < 5) {
    interval.value = 5;
  } else if (val > 300) {
    interval.value = 300;
  } else if (!Number.isInteger(val)) {
    interval.value = Math.round(val);
  }
});

watch([autoStart, autoReconnect, interval, minimizeToTray], () => {
  if (props.open) saveSettings();
});
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm"
        @click.self="emit('update:open', false)"
      >
        <div class="w-[400px] bg-zinc-900 rounded-lg shadow-xl border border-zinc-800">
          <!-- 标题 -->
          <div class="flex items-center justify-between px-4 py-3 border-b border-zinc-800">
            <h2 class="text-sm font-medium">设置</h2>
            <button
              @click="emit('update:open', false)"
              class="p-1 rounded hover:bg-zinc-800 transition-colors"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              >
                <path d="M18 6 6 18" />
                <path d="m6 6 12 12" />
              </svg>
            </button>
          </div>

          <!-- 设置项 -->
          <div class="p-4 space-y-4">
            <!-- 开机自启动 -->
            <div class="flex items-center justify-between">
              <div>
                <div class="text-sm">开机自启动</div>
                <div class="text-xs text-zinc-500">系统启动时自动运行</div>
              </div>
              <button
                @click="autoStart = !autoStart"
                class="relative w-10 h-5 rounded-full transition-colors"
                :class="autoStart ? 'bg-emerald-500' : 'bg-zinc-700'"
              >
                <div
                  class="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-transform"
                  :class="autoStart ? 'translate-x-5' : 'translate-x-0.5'"
                ></div>
              </button>
            </div>

            <!-- 断线自动重连 -->
            <div class="flex items-center justify-between">
              <div>
                <div class="text-sm">断线自动重连</div>
                <div class="text-xs text-zinc-500">网络断开时自动重新认证</div>
              </div>
              <button
                @click="autoReconnect = !autoReconnect"
                class="relative w-10 h-5 rounded-full transition-colors"
                :class="autoReconnect ? 'bg-emerald-500' : 'bg-zinc-700'"
              >
                <div
                  class="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-transform"
                  :class="autoReconnect ? 'translate-x-5' : 'translate-x-0.5'"
                ></div>
              </button>
            </div>

            <!-- 检测间隔 -->
            <div>
              <div class="flex items-center justify-between mb-2 gap-2">
                <div class="min-w-0">
                  <div class="text-sm">检测间隔</div>
                  <div class="text-xs text-zinc-500">箭头步进 5s，可手动键入任意整数</div>
                </div>
                <div class="flex items-center gap-1 shrink-0">
                  <input
                    v-model.number="interval"
                    type="number"
                    min="5"
                    max="300"
                    step="5"
                    class="w-16 px-2 py-1 bg-zinc-800 border border-zinc-700 rounded text-sm text-right focus:outline-none focus:border-zinc-500 transition-colors"
                  />
                  <span class="text-xs text-zinc-500">秒</span>
                </div>
              </div>
              <input
                v-model.number="interval"
                type="range"
                min="5"
                max="300"
                step="5"
                class="w-full h-1 bg-zinc-700 rounded-lg appearance-none cursor-pointer"
              />
              <div class="flex justify-between mt-1 text-[10px] text-zinc-600">
                <span>5秒</span>
                <span>300秒</span>
              </div>
            </div>

            <!-- 最小化到托盘 -->
            <div class="flex items-center justify-between">
              <div>
                <div class="text-sm">最小化到托盘</div>
                <div class="text-xs text-zinc-500">关闭窗口时最小化到系统托盘</div>
              </div>
              <button
                @click="minimizeToTray = !minimizeToTray"
                class="relative w-10 h-5 rounded-full transition-colors"
                :class="minimizeToTray ? 'bg-emerald-500' : 'bg-zinc-700'"
              >
                <div
                  class="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-transform"
                  :class="minimizeToTray ? 'translate-x-5' : 'translate-x-0.5'"
                ></div>
              </button>
            </div>
          </div>

        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
