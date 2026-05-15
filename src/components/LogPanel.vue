<script setup lang="ts">
import { ref, onMounted, nextTick, watch } from 'vue';
import { listen } from '@tauri-apps/api/event';

interface LogEntry {
  time: string;
  level: 'INFO' | 'WARN' | 'ERROR';
  message: string;
}

const logs = ref<LogEntry[]>([]);
const logContainer = ref<HTMLElement | null>(null);

function addLog(level: LogEntry['level'], message: string) {
  const now = new Date();
  const time = `${now.getHours().toString().padStart(2, '0')}:${now.getMinutes().toString().padStart(2, '0')}:${now.getSeconds().toString().padStart(2, '0')}`;
  logs.value.push({ time, level, message });

  // 限制日志数量
  if (logs.value.length > 500) {
    logs.value = logs.value.slice(-300);
  }
}

function scrollToBottom() {
  nextTick(() => {
    if (logContainer.value) {
      logContainer.value.scrollTop = logContainer.value.scrollHeight;
    }
  });
}

watch(logs, scrollToBottom, { deep: true });

onMounted(async () => {
  // 监听 Rust 侧推送的日志事件
  await listen<{ level: string; message: string }>('log-message', (event) => {
    const level = event.payload.level as LogEntry['level'];
    addLog(level, event.payload.message);
  });

  // 监听认证状态变化事件
  await listen<{ state: string; message: string }>('auth-state-changed', (event) => {
    addLog('INFO', `[状态] ${event.payload.message}`);
  });

  addLog('INFO', '应用已启动，等待配置...');
});

function getLevelClass(level: LogEntry['level']) {
  switch (level) {
    case 'INFO':
      return 'text-emerald-400';
    case 'WARN':
      return 'text-yellow-400';
    case 'ERROR':
      return 'text-red-400';
    default:
      return 'text-zinc-400';
  }
}
</script>

<template>
  <div class="flex flex-col h-full bg-zinc-950">
    <!-- 日志头部 -->
    <div class="flex items-center justify-between px-4 py-2 border-b border-zinc-800">
      <span class="text-xs text-zinc-500">运行日志</span>
      <button
        @click="logs = []"
        class="text-xs text-zinc-600 hover:text-zinc-400 transition-colors"
      >
        清空
      </button>
    </div>

    <!-- 日志内容 -->
    <div
      ref="logContainer"
      class="flex-1 overflow-y-auto p-4 font-mono text-xs leading-relaxed"
    >
      <div
        v-for="(log, index) in logs"
        :key="index"
        class="flex gap-2 py-0.5"
      >
        <span class="text-zinc-600 shrink-0">[{{ log.time }}]</span>
        <span
          :class="getLevelClass(log.level)"
          class="shrink-0 w-[40px] text-right"
        >
          {{ log.level }}
        </span>
        <span class="text-zinc-300 break-all">{{ log.message }}</span>
      </div>

      <div v-if="logs.length === 0" class="text-zinc-600 text-center py-8">
        暂无日志
      </div>
    </div>
  </div>
</template>
