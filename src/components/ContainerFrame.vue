<script setup lang="ts">
import { useAccentStyle, useWindowStyling } from '@/composables';
import VStack from './ui/view/VStack.vue';
import { useConfig } from '@/stores/config.ts';
import { ref, useTemplateRef, watch } from 'vue';

useConfig();

const { defaultBackground } = useWindowStyling();
const { accentStyle } = useAccentStyle();

const transitionClass = ref<string[]>([]);

let timeout = setTimeout(() => { }, 0);

watch(() => accentStyle.value, () => { 
    transitionClass.value = ["mofu-color-transition"];

    clearTimeout(timeout);
    timeout = setTimeout(() => { 
        transitionClass.value = [];
    }, 600);

    const styles = accentStyle.value;
    for (const key in styles) {
        // @ts-ignore
        document.documentElement.attributeStyleMap.set(key, styles[key]);
    }
}, {
    immediate: true
});
</script>

<template>
    <VStack class="min-h-0 min-w-0 w-screen h-screen max-w-screen max-h-screen overscroll-none overflow-hidden" 
        :class="[...transitionClass, defaultBackground]">
        <slot />
    </VStack>
</template>