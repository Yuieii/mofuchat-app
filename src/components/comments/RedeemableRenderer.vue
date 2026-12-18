<script setup lang="ts">
import { MofuRedeemableRenderer } from '@/stores/events';
import VStack from '../ui/view/VStack.vue';
import HStack from '../ui/view/HStack.vue';
import { commonContainerClasses } from './index.ts';

const { renderer } = defineProps<{
    renderer: MofuRedeemableRenderer
}>();
</script>

<template>
    <HStack alignment="center" :class="commonContainerClasses">
        <VStack class="px-3">
            <img v-if="renderer.image.type === 'colored'" :src="renderer.image.url" class="w-10 h-10" alt="Reward" />
            <div v-else class="bg-app-text dark:bg-accent-100 mask-(--mofu-reward-image) mask-no-repeat mask-center mask-contain w-10 h-10" :style="{ '--mofu-reward-image': `url(${renderer.image.url})` }" />
        </VStack>
        <VStack grow class="shrink! pr-3 min-w-0">
            <span class="text-xs text-nowrap">{{ $t("events.comments.redeemed.hint", [$n(renderer.amount, "decimal"), $t(`events.comments.redeemed.units.${renderer.unit}`, renderer.amount)], renderer.amount) }}</span>
            <span class="text-base -my-[1.5px]">{{ renderer.title }}</span>
            <span class="text-xs opacity-70">{{ renderer.description ?? $t("events.comments.redeemed.descriptionFallback") }}</span>
        </VStack>
    </HStack>
</template>