<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalSize } from '@tauri-apps/api/dpi';
import type { UnlistenFn } from '@tauri-apps/api/event';
import StatusPanel from '../components/StatusPanel.vue';
import LoginForm from '../components/LoginForm.vue';
import LogPanel from '../components/LogPanel.vue';
import SettingDialog from '../components/SettingDialog.vue';
import AboutDialog from '../components/AboutDialog.vue';

const showSettings = ref(false);
const showAbout = ref(false);
const appWindow = getCurrentWindow();

// 布局参数（全部为 logical px，与 tauri.conf.json 的窗口配置同坐标系）
const LEFT_MIN = 260;
const LEFT_MAX = 480;
const LEFT_DEFAULT = 300;
const SPLITTER = 4; // 分隔条宽度
const LOG_MIN_VISIBLE = 220; // 日志区低于此宽度自动收起
const LOG_RESTORE = 420; // 程序拉大窗口时给日志预留宽度

const leftPanelWidth = ref(LEFT_DEFAULT);

// 关键：窗口尺寸统一走 Tauri 的 logical 坐标系，不用 window.innerWidth。
// window.innerWidth 是 CSS px，不同 DPI 缩放下与 Tauri LogicalSize 的基准
// 可能不一致，导致 minSize 兜底判断失效——这正是"换台缩放不同的电脑
// 能把窗口缩得更小"的根因。
let scale = 1;
let winLogicalH = 560;
const winLogicalW = ref(LEFT_DEFAULT + SPLITTER + LOG_RESTORE);

async function readWinSize() {
  const sz = await appWindow.innerSize(); // PhysicalSize
  winLogicalW.value = Math.round(sz.width / scale);
  winLogicalH = Math.round(sz.height / scale);
}

// 日志板可见性完全由窗口宽度决定，切换按钮只调整窗口大小
const showLogPanel = computed(
  () => winLogicalW.value - leftPanelWidth.value - SPLITTER >= LOG_MIN_VISIBLE
);

let resizing = false; // 防止 setSize → resize event → 再次 setSize 的循环

async function setWindowWidth(width: number) {
  try {
    resizing = true;
    await appWindow.setSize(new LogicalSize(width, winLogicalH));
    winLogicalW.value = width;
  } catch (e) {
    console.error('setSize failed:', e);
  } finally {
    // 等下一帧再放开，避免本次 setSize 触发的 resize event 干扰
    setTimeout(() => {
      resizing = false;
    }, 50);
  }
}

async function toggleLogPanel() {
  if (showLogPanel.value) {
    await setWindowWidth(leftPanelWidth.value);
  } else {
    await setWindowWidth(leftPanelWidth.value + SPLITTER + LOG_RESTORE);
  }
}

// 同步窗口最小宽度：日志收起时只允许缩到左侧宽，避免出现"空白黑框还能继续缩窄"
async function syncMinWidth() {
  try {
    const target = showLogPanel.value
      ? leftPanelWidth.value + SPLITTER + LOG_MIN_VISIBLE
      : leftPanelWidth.value;
    await appWindow.setMinSize(new LogicalSize(target, 380));
  } catch (e) {
    console.error('setMinSize failed:', e);
  }
}

watch([showLogPanel, leftPanelWidth], syncMinWidth, { immediate: true });

// 拖动结束后纠正窗口宽度。两种触发：
//   1. underflow：窗口被拖到比"最小宽度"还小（OS 的 setMinSize 在无边框窗口下有 10+px 偏差），拉回到最小宽
//   2. overflow：日志收起后窗口右边还残留黑框，弹缩到左侧宽
// 必须延后到拖动停止 —— 拖动期间立即 setSize 会被 OS 的 user drag 覆盖（"闪一下又回去"）
let pendingFitTimer: ReturnType<typeof setTimeout> | null = null;

function schedulePendingFit(target: number, delay: number) {
  if (pendingFitTimer) clearTimeout(pendingFitTimer);
  pendingFitTimer = setTimeout(() => {
    pendingFitTimer = null;
    if (resizing) return;
    if (Math.abs(winLogicalW.value - target) > 1) {
      setWindowWidth(target);
    }
  }, delay);
}

// ---- 分隔条拖拽 ----
let dragStartX = 0;
let dragStartW = 0;

function onSplitterDown(e: MouseEvent) {
  dragStartX = e.clientX;
  dragStartW = leftPanelWidth.value;
  document.body.style.cursor = 'col-resize';
  document.body.style.userSelect = 'none';
  document.addEventListener('mousemove', onSplitterMove);
  document.addEventListener('mouseup', onSplitterUp);
  e.preventDefault();
}

function onSplitterMove(e: MouseEvent) {
  const delta = e.clientX - dragStartX;
  let next = dragStartW + delta;
  next = Math.max(LEFT_MIN, Math.min(LEFT_MAX, next));
  leftPanelWidth.value = next;
}

function onSplitterUp() {
  document.body.style.cursor = '';
  document.body.style.userSelect = '';
  document.removeEventListener('mousemove', onSplitterMove);
  document.removeEventListener('mouseup', onSplitterUp);
}

// ---- 窗口/布局状态持久化 ----
const SIZE_KEY = 'campus-autoauth:windowSize';
const LEFT_KEY = 'campus-autoauth:leftWidth';

let saveSizeTimer: ReturnType<typeof setTimeout> | null = null;
function persistWindowSize() {
  if (saveSizeTimer) clearTimeout(saveSizeTimer);
  saveSizeTimer = setTimeout(() => {
    saveSizeTimer = null;
    try {
      localStorage.setItem(
        SIZE_KEY,
        JSON.stringify({ w: winLogicalW.value, h: winLogicalH })
      );
    } catch {
      /* ignore */
    }
  }, 250);
}

watch(leftPanelWidth, (w) => {
  try {
    localStorage.setItem(LEFT_KEY, String(w));
  } catch {
    /* ignore */
  }
});

// 窗口尺寸变化后的兜底纠正（基于 logical 宽度，DPI 无关）
function handleFit() {
  const minTarget = showLogPanel.value
    ? leftPanelWidth.value + SPLITTER + LOG_MIN_VISIBLE
    : leftPanelWidth.value;

  if (winLogicalW.value < minTarget - 0.5) {
    // OS minSize 没顶住（无边框窗口约 14px 偏差），JS 软兜底，拖动停止后拉回
    schedulePendingFit(minTarget, 80);
  } else if (!showLogPanel.value && winLogicalW.value > leftPanelWidth.value + 2) {
    // 日志收起但窗口右边还残留黑框，弹缩到左侧宽
    schedulePendingFit(leftPanelWidth.value, 180);
  } else if (pendingFitTimer) {
    clearTimeout(pendingFitTimer);
    pendingFitTimer = null;
  }
}

async function restorePersistedLayout() {
  // 1. 左侧宽度
  const savedLeft = parseInt(localStorage.getItem(LEFT_KEY) ?? '', 10);
  if (!isNaN(savedLeft) && savedLeft >= LEFT_MIN && savedLeft <= LEFT_MAX) {
    leftPanelWidth.value = savedLeft;
  }
  // 2. 窗口尺寸（持久化的是 logical px）
  const raw = localStorage.getItem(SIZE_KEY);
  if (!raw) return;
  try {
    const { w, h } = JSON.parse(raw) as { w?: number; h?: number };
    if (typeof w === 'number' && typeof h === 'number' && w >= 280 && h >= 380) {
      resizing = true;
      await appWindow.setSize(new LogicalSize(w, h));
      winLogicalW.value = w;
      winLogicalH = h;
      setTimeout(() => {
        resizing = false;
      }, 50);
    }
  } catch {
    /* ignore */
  }
}

let unResized: UnlistenFn | null = null;
let unScaleChanged: UnlistenFn | null = null;

onMounted(async () => {
  scale = await appWindow.scaleFactor();
  await restorePersistedLayout();
  await readWinSize();
  // 恢复 layout 后再同步一次 minSize，确保 capability 改动生效后即时应用
  await syncMinWidth();

  // Tauri 原生 resize 事件：payload 是物理像素，统一换算成 logical
  unResized = await appWindow.onResized(({ payload }) => {
    if (resizing) return;
    winLogicalW.value = Math.round(payload.width / scale);
    winLogicalH = Math.round(payload.height / scale);
    persistWindowSize();
    handleFit();
  });

  // 跨显示器 / 系统缩放变化：刷新 scale 并按新 DPI 重算
  unScaleChanged = await appWindow.onScaleChanged(({ payload }) => {
    scale = payload.scaleFactor;
    winLogicalW.value = Math.round(payload.size.width / scale);
    winLogicalH = Math.round(payload.size.height / scale);
    syncMinWidth();
  });
});

onUnmounted(() => {
  unResized?.();
  unScaleChanged?.();
});

async function minimizeWindow() {
  try {
    await appWindow.minimize();
  } catch (e) {
    console.error('minimize failed:', e);
  }
}

async function closeWindow() {
  try {
    await appWindow.close();
  } catch (e) {
    console.error('close failed:', e);
  }
}
</script>

<template>
  <div class="flex flex-col h-screen">
    <!-- 自定义标题栏：拖拽完全交给 data-tauri-drag-region 原生处理 -->
    <div
      data-tauri-drag-region
      class="flex items-center justify-between h-10 px-4 bg-zinc-900 border-b border-zinc-800 select-none"
    >
      <div
        data-tauri-drag-region
        class="flex items-center gap-2 flex-1 h-full min-w-0 overflow-hidden"
      >
        <div
          data-tauri-drag-region
          class="w-5 h-5 rounded-full bg-emerald-500 shadow-md shadow-emerald-500/40 flex items-center justify-center"
        >
          <svg
            data-tauri-drag-region
            xmlns="http://www.w3.org/2000/svg"
            width="11"
            height="11"
            viewBox="0 0 24 24"
            fill="none"
            stroke="white"
            stroke-width="2.2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M5 12.55a11 11 0 0 1 14.08 0" />
            <path d="M1.42 9a16 16 0 0 1 21.16 0" />
            <path d="M8.53 16.11a6 6 0 0 1 6.95 0" />
            <line x1="12" x2="12.01" y1="20" y2="20" />
          </svg>
        </div>
        <span
          data-tauri-drag-region
          class="text-sm font-medium text-zinc-300 whitespace-nowrap truncate"
          >CQU网络自动认证</span
        >
      </div>
      <!-- 按钮区：显式声明不是拖拽区域（否则被外层 data-tauri-drag-region 继承） -->
      <div data-tauri-drag-region="false" class="flex items-center gap-1 pl-3">
        <button
          @click="toggleLogPanel"
          class="p-1.5 rounded hover:bg-zinc-800 transition-colors text-zinc-300"
          type="button"
          :title="showLogPanel ? '收起日志' : '展开日志'"
        >
          <!-- 显示中：« 提示点击会向左收窗口；收起后：» 提示点击会向右拉宽 -->
          <svg
            v-if="showLogPanel"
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
            <path d="m11 17-5-5 5-5" />
            <path d="m18 17-5-5 5-5" />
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
            <path d="m13 17 5-5-5-5" />
            <path d="m6 17 5-5-5-5" />
          </svg>
        </button>
        <button
          @click="showSettings = true"
          class="p-1.5 rounded hover:bg-zinc-800 transition-colors text-zinc-300"
          type="button"
          title="设置"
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
            <path
              d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"
            />
            <circle cx="12" cy="12" r="3" />
          </svg>
        </button>
        <button
          @click="minimizeWindow"
          class="p-1.5 rounded hover:bg-zinc-800 transition-colors text-zinc-300"
          type="button"
          title="最小化"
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
            <path d="M5 12h14" />
          </svg>
        </button>
        <button
          @click="closeWindow"
          class="p-1.5 rounded hover:bg-red-500/20 hover:text-red-400 transition-colors text-zinc-300"
          type="button"
          title="关闭"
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
    </div>

    <!-- 主内容区域 -->
    <div class="flex flex-1 overflow-hidden">
      <!-- 左侧面板：固定宽度（可通过分隔条调整），不会铺满 -->
      <div
        class="flex flex-col bg-zinc-900 border-r border-zinc-800 overflow-y-auto shrink-0"
        :style="{ width: leftPanelWidth + 'px' }"
      >
        <StatusPanel />
        <LoginForm />
        <div
          class="px-3 py-2 border-t border-zinc-800 flex items-center justify-center shrink-0 select-none"
        >
          <button
            @click="showAbout = true"
            class="text-[11px] text-zinc-500 hover:text-zinc-300 transition-colors"
            type="button"
          >
            关于
          </button>
        </div>
      </div>

      <!-- 分隔条：仅日志可见时显示，拖动调整左侧宽度 -->
      <div
        v-if="showLogPanel"
        @mousedown="onSplitterDown"
        class="w-1 cursor-col-resize bg-zinc-800/40 hover:bg-emerald-500/40 active:bg-emerald-500/60 transition-colors shrink-0 select-none"
        :title="'拖动调整面板宽度（' + LEFT_MIN + '~' + LEFT_MAX + 'px）'"
      ></div>

      <!-- 日志面板：用 v-show 而非 v-if —— 保持组件挂载，确保日志在收起期间仍持续累积 -->
      <div v-show="showLogPanel" class="flex-1 min-w-0">
        <LogPanel />
      </div>
    </div>

    <!-- 状态栏 -->
    <div
      class="flex items-center justify-between h-6 px-4 bg-zinc-900 border-t border-zinc-800 text-[11px] text-zinc-500 select-none"
    >
      <span>就绪</span>
      <span>v0.1.0</span>
    </div>

    <!-- 设置对话框 -->
    <SettingDialog v-model:open="showSettings" />
    <!-- 关于对话框 -->
    <AboutDialog v-model:open="showAbout" />
  </div>
</template>
