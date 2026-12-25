<script setup lang="ts">
import { MofuComment } from '@/stores/events';
import AuthorName from './AuthorName.vue';
import { computed } from 'vue';

const { comment } = defineProps<{
    comment: MofuComment
}>();

const effectiveName = computed(() => {
    return comment.data.displayName ?? comment.data.name ?? "?";
});
</script>

<template>
    <AuthorName :displayName="effectiveName" :userName="comment.data.name ?? '?'" />
</template>