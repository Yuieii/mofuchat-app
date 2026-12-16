<script setup lang="ts">
import { Spoiler } from 'mdast';
import { ref } from 'vue';
import ChangelogRenderer from './ChangelogRenderer.vue';

const { node } = defineProps<{
    node: Spoiler
}>();

const reveal = ref(false);
</script>

<template>
    <span class="not-print:bg-accent-subtle-bg-2 not-print:rounded-md cursor-pointer" @click="reveal = !reveal">
        <span :class="[...(reveal ? [] : ['not-print:opacity-0'])]">
            <ChangelogRenderer v-for="child in node.children" :root="child" />
        </span>
    </span>
</template>