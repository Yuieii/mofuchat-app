<script setup lang="ts">
import { useAccentStyle, useTheme, useWindowStyling } from '@/composables';
import VStack from './ui/view/VStack.vue';
import { useConfig } from '@/stores/config.ts';
import { computed, ref, watch } from 'vue';
import ZStack from './ui/view/ZStack.vue';
import { useToasts } from '@/toast.ts';
import HStack from './ui/view/HStack.vue';
import { FontAwesome } from './ui/icons/index.ts';
import Spacer from './ui/view/Spacer.vue';

useConfig();

const { defaultBackground } = useWindowStyling();
const { theme, isDark } = useTheme();
const { accentStyle } = useAccentStyle();
const { toasts, removeToast, notifyPill, notifyCard } = useToasts();

const toastPills = computed(() => toasts.value.filter(t => t.placement === "top"));
const toastCards = computed(() => toasts.value.filter(t => t.placement === "corner"));

const transitionClass = ref<string[]>([]);

let timeout = setTimeout(() => { }, 0);

function setTransition() {
    transitionClass.value = ["mofu-color-transition"];

    clearTimeout(timeout);
    timeout = setTimeout(() => { 
        transitionClass.value = [];
    }, 600);
}

watch(() => theme.value, theme => {
    setTransition();

    const classes = document.documentElement.classList;
    classes.forEach(c => { 
        if (c.startsWith("theme-")) {
            classes.remove(c);
        }
    });

    if (theme === "light" || theme === "dark") {
        classes.add("theme-accent");
    } else {
        classes.add(`theme-${theme}`);
    }
}, {
    immediate: true
});

watch(() => isDark.value, value => { 
    setTransition();

    document.documentElement.classList.remove("scheme-only-dark", "scheme-only-light");
    document.documentElement.classList.add(`scheme-only-${value ? 'dark' : 'light'}`);
}, {
    immediate: true
});

watch(() => accentStyle.value, () => { 
    setTransition();

    const styles = accentStyle.value;
    for (const key in styles) {
        // @ts-ignore
        document.documentElement.attributeStyleMap.set(key, styles[key]);
    }
}, {
    immediate: true
});
</script>

<style lang="scss" scoped>
.mofu-pill-enter-active,
.mofu-pill-leave-active {
    transition: all 0.24s cubic-bezier(0.22, 1, 0.36, 1);
}
.mofu-pill-enter-from,
.mofu-pill-leave-to {
    opacity: 0;
    transform: translateY(-10px) scale(0.95);
}

.mofu-card-enter-active,
.mofu-card-leave-active {
    transition: all 0.28s cubic-bezier(0.22, 1, 0.36, 1);
}
.mofu-card-enter-from {
    opacity: 0;
    transform: translateX(24px) scale(0.97);
}
.mofu-card-leave-to {
    opacity: 0;
    transform: translateX(16px) scale(0.97);
}
.mofu-card-move {
    transition: transform 0.25s ease;
}
</style>

<template>
    <ZStack class="w-screen h-screen max-w-screen max-h-screen overflow-clip"
        :class="[...transitionClass, defaultBackground]">
        <VStack class="min-h-0 min-w-0 w-screen h-screen max-w-screen max-h-screen overscroll-none overflow-hidden">
            <slot />
        </VStack>
        <div class="min-h-0 min-w-0 w-screen h-screen max-w-screen max-h-screen overscroll-none overflow-hidden pointer-events-none z-1000">
            <VStack :spacing="4" alignment="center" class="fixed top-13 w-screen">
                <TransitionGroup name="mofu-pill">
                    <HStack v-for="pill in toastPills"
                        :key="pill.id"
                        :spacing="2"
                        :class="[
                            'pointer-events-auto', 'bg-accent-50', 'bg-accent-alpha-70', 'dark:bg-accent-850', 'dark:bg-accent-alpha-70',
                            'text-app-text', 'fill-app-text', 'px-4', 'py-2', 'rounded-full',
                            'overflow-clip', 'backdrop-blur-xl', 'border', 'border-accent-50', 'dark:border-accent-600', 'drop-shadow-[0_0_0.5em]',
                            'drop-shadow-accent-500', 'drop-shadow-accent-alpha-70'
                        ]">
                        <FontAwesome.CircleInfo v-if="pill.variant === 'info'" class="w-5 -ml-1" />
                        <FontAwesome.CircleCheck v-if="pill.variant === 'success'" class="w-5 -ml-1 fill-lime-600 dark:fill-lime-400" />
                        <FontAwesome.CircleXmark v-if="pill.variant === 'error'" class="w-5 -ml-1 fill-red-600 dark:fill-red-400" />
                        {{ pill.title }}
                    </HStack>
                </TransitionGroup>
            </VStack>
            <VStack :spacing="4" alignment="trailing" class="fixed bottom-4 right-4 w-screen">
                <TransitionGroup name="mofu-card">
                    <HStack v-for="card in toastCards"
                        :key="card.id"
                        :class="[
                            'pointer-events-auto', 'bg-accent-50', 'bg-accent-alpha-70', 'dark:bg-accent-850', 'dark:bg-accent-alpha-70',
                            'text-app-text', 'fill-app-text', 'dark:text-accent-200', 'dark:fill-accent-200', 'rounded-xl', 'overflow-clip', 'backdrop-blur-xl',
                            'drop-shadow-[0_0_0.5em]', 'drop-shadow-accent-500', 'drop-shadow-accent-alpha-70',
                        ]">
                        <div class="w-1.5"
                            :class="[
                                ...(card.variant === 'info' ? ['bg-accent-500'] : []),
                                ...(card.variant === 'success' ? ['bg-lime-600'] : []),
                                ...(card.variant === 'error' ? ['bg-red-600'] : []),
                            ]">
                        </div>
                        <VStack alignment="leading" class="px-2 py-2.5">
                            <FontAwesome.CircleInfo v-if="card.variant === 'info'" class="w-5" />
                            <FontAwesome.CircleCheck v-if="card.variant === 'success'" class="w-5 fill-lime-600 dark:fill-lime-400" />
                            <FontAwesome.CircleXmark v-if="card.variant === 'error'" class="w-5 fill-red-600 dark:fill-red-400" />
                        </VStack>
                        <VStack alignment="leading" class="pr-4 py-2">
                            <HStack :spacing="2">
                                <VStack>{{ card.title }}</VStack>
                                <Spacer />
                                <button class="cursor-pointer rounded-full p-1.5 bg-subtle-bg-3 hover:bg-subtle-bg-3 hover:scale-[1.05] transition active:scale-[1]"
                                    @click="removeToast(card.id)">
                                    <FontAwesome.Xmark class="size-3" />
                                </button>
                            </HStack>
                            <div v-if="card.description">
                                {{ card.description }}
                            </div>
                        </VStack>
                    </HStack>
                </TransitionGroup>
            </VStack>
        </div>
    </ZStack>
</template>