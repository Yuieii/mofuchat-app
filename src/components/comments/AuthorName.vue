<script setup lang="ts">
import HStack from '../ui/view/HStack.vue';
import { computed } from 'vue';

const { displayName, userName } = defineProps<{
    displayName?: string;
    userName: string;
}>();

const effectiveName = computed(() => {
    return displayName ?? userName ?? "?";
});
</script>

<template>
    <HStack alignment="baseline" :spacing="1">
        <span class="shrink-0">{{ effectiveName }}</span>
        <span v-if="displayName && displayName != userName" class="text-[87%] opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ userName }}</span>
    </HStack>
</template>