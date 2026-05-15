<script setup lang="ts">
// 注意：plugin-shell 也导出 open，必须改名，否则会和 prop `open` 冲突，
// 导致模板里 v-if="open" 引用到这个函数（永远 truthy），对话框永远显示且关不掉。
import { open as shellOpen } from '@tauri-apps/plugin-shell';

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void;
}>();

async function openExternal(url: string) {
  try {
    await shellOpen(url);
  } catch (e) {
    console.error('open url failed:', e);
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm"
        @click.self="emit('update:open', false)"
      >
        <div class="w-[420px] bg-zinc-900 rounded-lg shadow-xl border border-zinc-800">
          <!-- 标题 -->
          <div class="flex items-center justify-between px-4 py-3 border-b border-zinc-800">
            <h2 class="text-sm font-medium">关于</h2>
            <button
              @click="emit('update:open', false)"
              class="p-1 rounded hover:bg-zinc-800 transition-colors"
              type="button"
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

          <!-- 内容 -->
          <div class="p-6 flex flex-col items-center text-center gap-3">
            <div
              class="w-12 h-12 rounded-full bg-emerald-500 shadow-lg shadow-emerald-500/50 flex items-center justify-center"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="white"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              >
                <path d="M5 12.55a11 11 0 0 1 14.08 0" />
                <path d="M1.42 9a16 16 0 0 1 21.16 0" />
                <path d="M8.53 16.11a6 6 0 0 1 6.95 0" />
                <line x1="12" x2="12.01" y1="20" y2="20" />
              </svg>
            </div>
            <div>
              <div class="text-base font-semibold text-zinc-100">CQU网络自动认证</div>
              <div class="text-xs text-zinc-500 mt-0.5">Campus AutoAuth · v0.1.0</div>
            </div>

            <p class="text-xs text-zinc-400 leading-relaxed">
              基于 eportal 协议的校园网自动登录与断线重连工具，常驻系统托盘，<br />
              心跳检测、自动重连、开机自启动一应俱全。
            </p>

            <!-- 作者 -->
            <div class="w-full pt-3 border-t border-zinc-800 text-[11px]">
              <div class="flex items-center justify-between px-1 mb-1.5">
                <span class="text-zinc-500">作者</span>
                <button
                  @click="openExternal('https://github.com/LuckyEnough-Z')"
                  class="text-zinc-300 hover:text-emerald-400 transition-colors font-mono"
                  type="button"
                  title="https://github.com/LuckyEnough-Z"
                >
                  LuckyEnough-Z
                </button>
              </div>

              <!-- 致谢 -->
              <div class="flex items-start justify-between px-1 gap-3">
                <span class="text-zinc-500 shrink-0">致谢</span>
                <button
                  @click="openExternal('https://github.com/haowang02/cqu-net-auth')"
                  class="text-zinc-300 hover:text-emerald-400 transition-colors font-mono text-right"
                  type="button"
                  title="协议参考自 haowang02/cqu-net-auth"
                >
                  haowang02/cqu-net-auth
                </button>
              </div>
            </div>

            <!-- 技术栈 -->
            <div
              class="w-full grid grid-cols-2 gap-2 text-[11px] text-zinc-500 pt-3 border-t border-zinc-800"
            >
              <div class="flex justify-between px-1">
                <span>前端</span>
                <span class="text-zinc-300 font-mono">Vue 3 + Vite</span>
              </div>
              <div class="flex justify-between px-1">
                <span>后端</span>
                <span class="text-zinc-300 font-mono">Tauri 2 + Rust</span>
              </div>
              <div class="flex justify-between px-1">
                <span>UI</span>
                <span class="text-zinc-300 font-mono">Tailwind CSS</span>
              </div>
              <div class="flex justify-between px-1">
                <span>License</span>
                <span class="text-zinc-300 font-mono">MIT</span>
              </div>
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
