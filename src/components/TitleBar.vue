<script setup lang="ts">
import { FontAwesome } from './ui/icons/index.ts';
import { platform } from "@tauri-apps/plugin-os";
import { getCurrentWindow } from '@tauri-apps/api/window';
import { PRODUCT_NAME } from '../constants.ts';
import { onMounted, ref, toRef } from "vue";
import { useTheme } from '../composables/index.ts';

const { title, height } = defineProps<{
    title?: string,
    height?: number,
}>();

const currentPlatform = platform();

const maximizable = ref(false);
const minimizable = ref(false);

const maximized = ref(false);

const titleBarHeight = (() => { 
    const isMain = getCurrentWindow().label === "main";

    switch (currentPlatform) {
        case "macos":
            return isMain ? "48px" : "35px";
        default:
            return isMain ? "40px" : "30px";
    }
})();

async function toggleMaximize() {
    const window = getCurrentWindow();
    await window.toggleMaximize();
    maximized.value = await window.isMaximized();
}

const { theme, isAccentTheme } = useTheme();

const titleBarClasses = toRef(() => {
    if (isAccentTheme.value) {
        return "bg-accent-600";
    }

    switch (theme.value) {
        case "leonida":
            return "bg-accent-600 bg-linear-leonida bg-linear-leonida-alpha-20";
        default:
            return "bg-accent-600";
    }
});

onMounted(async () => {
    const window = getCurrentWindow();
    maximizable.value = await window.isMaximizable();
    minimizable.value = await window.isMinimizable();
    maximized.value = await window.isMaximized();
});
</script>

<template>
    <header data-tauri-drag-region class="shrink-0 flex flex-col text-white" :class="titleBarClasses" >
        <!-- Title bar-->
        <div class="relative flex flex-col items-stretch text-[95%]" :style="{ height: titleBarHeight }">
            <div data-tauri-drag-region class="flex flex-row h-full items-center justify-center absolute"> 
                <!-- Title bar center, floating on top -->
                <div data-tauri-drag-region class="flex flex-row w-screen items-center justify-center grow">
                    <span data-tauri-drag-region class="opacity-50 text-[85%] leading-[1] text-center font-black">
                        <slot name="title">{{ title ?? PRODUCT_NAME }}</slot>
                    </span>
                </div>
            </div>

            <div data-tauri-drag-region class="z-1 flex flex-row h-full items-center justify-between">
                <div data-tauri-drag-region class="flex flex-row px-3 self-stretch items-center gap-2">
                    <!-- Title bar left side -->
                    <div v-if="currentPlatform === 'macos'" data-tauri-drag-region class="opacity-0 flex flex-row items-stretch px-2 bg-green-500">
                        <div class="w-[55px] h-full bg-red-500"></div>
                    </div>

                    <div data-tauri-drag-region class="flex flex-row gap-2">
                        <slot name="left" />
                    </div>
                </div>

                <div data-tauri-drag-region class="flex flex-row h-full self-stretch items-center">
                    <!-- Title bar right side -->
                    <div data-tauri-drag-region class="flex flex-row gap-2 px-3 py-0">
                        <slot name="right" />
                    </div>

                    <div v-if="currentPlatform !== 'macos'" data-tauri-drag-region class="flex flex-row self-stretch items-stretch">
                        <button v-if="minimizable" class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-accent-400 transition" @click="getCurrentWindow().minimize()">
                            <FontAwesome.WindowMinimize class="h-4 fill-white" />
                        </button>
                        <button v-if="maximizable" class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-accent-400 transition" @click="toggleMaximize()">
                            <FontAwesome.WindowRestore v-if="maximized" class="h-4 fill-white" />
                            <FontAwesome.Square v-else class="h-4 fill-white" />
                        </button>
                        <button class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-red-500 transition" @click="getCurrentWindow().close()">
                            <FontAwesome.Xmark class="h-4 fill-white" />
                        </button>
                    </div>
                </div>
            </div>
        </div>

        <div>
            <slot />
        </div>
    </header>
</template>