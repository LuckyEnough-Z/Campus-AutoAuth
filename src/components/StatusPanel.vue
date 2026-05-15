<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const authState = ref<'init' | 'auth' | 'unauth' | 'uncertain'>('init');
const localIp = ref('检测中...');
const userName = ref('');
const isMonitoring = ref(false);
const internetOk = ref<boolean | null>(null);

const PRIVACY_KEY = 'campus-autoauth:privacyMasked';
const privacyMasked = ref(localStorage.getItem(PRIVACY_KEY) === '1');

function togglePrivacy() {
  privacyMasked.value = !privacyMasked.value;
  localStorage.setItem(PRIVACY_KEY, privacyMasked.value ? '1' : '0');
}

function maskIp(ip: string): string {
  // 跳过占位文案
  if (!ip || ip === '检测中...' || ip === '获取失败') return ip;
  // IPv4: 中间两段脱敏
  const v4 = ip.split('.');
  if (v4.length === 4 && v4.every((p) => /^\d+$/.test(p))) {
    return `${v4[0]}.***.***.${v4[3]}`;
  }
  // 其他格式（IPv6 等）：保留前 3、后 3 字符
  if (ip.length <= 6) return '*'.repeat(ip.length);
  return `${ip.slice(0, 3)}***${ip.slice(-3)}`;
}

function maskName(name: string): string {
  if (!name) return name;
  const chars = Array.from(name);
  if (chars.length === 1) return '*';
  if (chars.length === 2) return `${chars[0]}*`;
  return `${chars[0]}${'*'.repeat(chars.length - 2)}${chars[chars.length - 1]}`;
}

const displayIp = computed(() => (privacyMasked.value ? maskIp(localIp.value) : localIp.value));
const displayName = computed(() =>
  privacyMasked.value ? maskName(userName.value) : userName.value
);

// 综合状态：认证 + 外网联通性合并显示，颜色按"实际可用性"分级
const combinedStatus = computed(() => {
  if (authState.value === 'init') {
    return { text: '初始化中', tone: 'zinc' as const };
  }
  if (authState.value === 'uncertain') {
    return { text: '状态未知', tone: 'yellow' as const };
  }
  if (authState.value === 'unauth') {
    return { text: '未认证', tone: 'red' as const };
  }
  // 已认证：再看外网
  if (internetOk.value === false) {
    return { text: '已认证 · 无外网', tone: 'yellow' as const };
  }
  if (internetOk.value === true) {
    return { text: '已认证 · 在线', tone: 'emerald' as const };
  }
  // 已认证但外网状态未知（首次探测尚未完成）
  return { text: '已认证', tone: 'emerald' as const };
});

async function fetchLocalIp() {
  try {
    localIp.value = await invoke<string>('get_local_ip');
  } catch (e) {
    localIp.value = '获取失败';
  }
}

onMounted(async () => {
  fetchLocalIp();

  // 监听认证状态变化
  await listen<{
    state: string;
    uid?: string;
    ip?: string;
    name?: string;
    internet?: boolean | null;
  }>('auth-state-changed', (event) => {
    const state = event.payload.state.toLowerCase() as typeof authState.value;
    authState.value = state;
    if (event.payload.ip) {
      localIp.value = event.payload.ip;
    }
    if (event.payload.name) {
      userName.value = event.payload.name;
    }
    internetOk.value =
      event.payload.internet === undefined ? null : event.payload.internet;
  });

  // 监听监控状态变化
  await listen<boolean>('monitor-toggle', (event) => {
    isMonitoring.value = event.payload;
  });
});
</script>

<template>
  <div class="p-4 border-b border-zinc-800 shrink-0">
    <!-- 状态指示器：颜色按"实际可用性"综合判定（认证 + 外网） -->
    <div class="flex items-center gap-3 mb-4">
      <div
        class="w-10 h-10 rounded-full flex items-center justify-center shrink-0"
        :class="{
          'bg-zinc-800': combinedStatus.tone === 'zinc',
          'bg-emerald-500/20': combinedStatus.tone === 'emerald',
          'bg-red-500/20': combinedStatus.tone === 'red',
          'bg-yellow-500/20': combinedStatus.tone === 'yellow',
        }"
      >
        <div
          class="w-4 h-4 rounded-full"
          :class="{
            'bg-zinc-600': combinedStatus.tone === 'zinc',
            'bg-emerald-500 shadow-lg shadow-emerald-500/50':
              combinedStatus.tone === 'emerald',
            'bg-red-500 shadow-lg shadow-red-500/50': combinedStatus.tone === 'red',
            'bg-yellow-500 shadow-lg shadow-yellow-500/50':
              combinedStatus.tone === 'yellow',
          }"
        ></div>
      </div>
      <div class="min-w-0">
        <div class="text-sm font-medium truncate">{{ combinedStatus.text }}</div>
        <div class="text-xs text-zinc-500">
          {{ isMonitoring ? '监控运行中' : '监控已停止' }}
        </div>
      </div>
    </div>

    <!-- 信息卡片 -->
    <div class="space-y-2">
      <div class="flex items-center justify-between p-2 rounded bg-zinc-800/50">
        <div class="flex items-center gap-1.5">
          <span class="text-xs text-zinc-500">内网 IP</span>
          <button
            @click="togglePrivacy"
            class="p-0.5 rounded hover:bg-zinc-700/50 text-zinc-500 hover:text-zinc-300 transition-colors"
            :title="privacyMasked ? '显示信息' : '隐藏信息'"
            type="button"
          >
            <!-- 睁眼：当前明文 -->
            <svg
              v-if="!privacyMasked"
              xmlns="http://www.w3.org/2000/svg"
              width="12"
              height="12"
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
            <!-- 闭眼：当前脱敏 -->
            <svg
              v-else
              xmlns="http://www.w3.org/2000/svg"
              width="12"
              height="12"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d="M9.88 9.88a3 3 0 1 0 4.24 4.24" />
              <path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68" />
              <path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61" />
              <line x1="2" x2="22" y1="2" y2="22" />
            </svg>
          </button>
        </div>
        <span class="text-xs font-mono">{{ displayIp }}</span>
      </div>
      <div v-if="userName" class="flex items-center justify-between p-2 rounded bg-zinc-800/50">
        <span class="text-xs text-zinc-500">用户</span>
        <span class="text-xs">{{ displayName }}</span>
      </div>
    </div>
  </div>
</template>
