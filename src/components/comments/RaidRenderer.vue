<script setup lang="ts">
import { MofuRaidRenderer, MofuRaidRendererV1, MofuRaidRendererV2 } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';
import { computed } from 'vue';

const { renderer } = defineProps<{
    renderer: MofuRaidRenderer
}>();

const fromShared = computed(() => {
    const v1 = renderer as unknown as Partial<MofuRaidRendererV1>;
    const v2 = renderer as unknown as Partial<MofuRaidRendererV2>;
    return v2.fromShared ?? v1.from_shared ?? false;
});
</script>

<template>
    <DetailedNotificationRenderer>
        <template #title>
            {{ fromShared ? $t("events.comments.raid.titleShared") : $t("events.comments.raid.title") }}
        </template>
        <template #subtitle>
            {{ $t("events.comments.raid.description", [$n(renderer.amount, "decimal")], renderer.amount) }}
        </template>
    </DetailedNotificationRenderer>
</template>