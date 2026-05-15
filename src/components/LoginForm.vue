<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const account = ref('');
const password = ref('');
const isMonitoring = ref(false);
const isLoading = ref(false);
const showPassword = ref(false);

async function loadConfig() {
  try {
    const config = await invoke<{ account: string; password: string }>('load_config');
    account.value = config.account || '';
    password.value = config.password || '';
  } catch (e) {
    console.error('Failed to load config:', e);
  }
}

async function saveConfig() {
  try {
    await invoke('save_config', {
      config: {
        account: account.value,
        password: password.value,
        isp: 'campus',
      },
    });
  } catch (e) {
    console.error('Failed to save config:', e);
  }
}

async function handleLogin() {
  if (!account.value || !password.value) return;

  isLoading.value = true;
  try {
    await saveConfig();
    await invoke('do_login', {
      config: {
        server_url: 'http://login.cqu.edu.cn:801',
        account: account.value,
        password: password.value,
        isp: 'campus',
      },
    });
  } catch (e) {
    console.error('Login failed:', e);
  } finally {
    isLoading.value = false;
  }
}

async function toggleMonitor() {
  try {
    if (isMonitoring.value) {
      await invoke('stop_monitor');
      isMonitoring.value = false;
    } else {
      await saveConfig();
      await invoke('start_monitor');
      isMonitoring.value = true;
    }
  } catch (e) {
    console.error('Failed to toggle monitor:', e);
  }
}

onMounted(async () => {
  loadConfig();

  // 监听监控状态变化（从托盘菜单触发）
  await listen<boolean>('monitor-toggle', (event) => {
    isMonitoring.value = event.payload;
  });

  // 监听托盘菜单的"开始监控"点击
  await listen('tray-monitor-toggle', () => {
    toggleMonitor();
  });
});
</script>

<template>
  <div class="flex-1 p-4 flex flex-col min-h-[280px]">
    <div class="space-y-3 flex-1">
      <!-- 账号输入 -->
      <div>
        <label class="text-xs text-zinc-500 mb-1 block">账号</label>
        <input
          v-model="account"
          type="text"
          placeholder="请输入学号"
          class="w-full px-3 py-2 bg-zinc-800 border border-zinc-700 rounded-md text-sm focus:outline-none focus:border-zinc-500 transition-colors"
        />
      </div>

      <!-- 密码输入 -->
      <div>
        <label class="text-xs text-zinc-500 mb-1 block">密码</label>
        <div class="relative">
          <input
            v-model="password"
            :type="showPassword ? 'text' : 'password'"
            placeholder="请输入密码"
            class="w-full pl-3 pr-9 py-2 bg-zinc-800 border border-zinc-700 rounded-md text-sm focus:outline-none focus:border-zinc-500 transition-colors"
          />
          <button
            @click="showPassword = !showPassword"
            class="absolute right-2 top-1/2 -translate-y-1/2 p-1 rounded text-zinc-500 hover:text-zinc-300 hover:bg-zinc-700/50 transition-colors"
            type="button"
            :title="showPassword ? '隐藏密码' : '显示密码'"
            tabindex="-1"
          >
            <svg
              v-if="!showPassword"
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
              <path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z" />
              <circle cx="12" cy="12" r="3" />
            </svg>
            <svg
              v-else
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
              <path d="M9.88 9.88a3 3 0 1 0 4.24 4.24" />
              <path
                d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"
              />
              <path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61" />
              <line x1="2" x2="22" y1="2" y2="22" />
            </svg>
          </button>
        </div>
      </div>
    </div>

    <!-- 操作按钮 -->
    <div class="space-y-2 mt-4">
      <button
        @click="handleLogin"
        :disabled="isLoading || !account || !password"
        class="w-full py-2.5 bg-zinc-100 text-zinc-900 rounded-md text-sm font-medium hover:bg-white transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
      >
        {{ isLoading ? '认证中...' : '立即认证' }}
      </button>
      <button
        @click="toggleMonitor"
        :disabled="!account || !password"
        class="w-full py-2.5 rounded-md text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        :class="
          isMonitoring
            ? 'bg-zinc-800 border border-zinc-600 text-zinc-300 hover:bg-zinc-700'
            : 'bg-zinc-800 border border-zinc-700 text-zinc-400 hover:bg-zinc-700'
        "
      >
        {{ isMonitoring ? '停止监控' : '开始监控' }}
      </button>
    </div>
  </div>
</template>
