<script setup lang="ts">
import { PRODUCT_NAME } from '@/constants';
import { FontAwesome } from '../icons';
import HStack from '../view/HStack.vue';
import VStack from '../view/VStack.vue';

</script>

<style lang="scss" scoped>
.bg-amber-stripe {
    background-image: repeating-linear-gradient(
        45deg,
        var(--color-amber-800),
        var(--color-amber-800) 10px,
        var(--color-amber-200) 10px,
        var(--color-amber-200) 20px,
    );
}
</style>

<template>
    <VStack class="mt-2 rounded-xl overflow-clip">
        <div class="h-1 bg-amber-800 bg-amber-stripe"></div>
        <HStack alignment="top" :spacing="1" class="p-2 text-sm bg-amber-200 text-amber-800 fill-amber-800">
            <div class="p-1">
                <FontAwesome.TriangleExclamation class="w-4" />
            </div>
            <div>
                <p>{{ $t("notice.indev.line1", [PRODUCT_NAME]) }}</p>
                <p>{{ $t("notice.indev.line2", [PRODUCT_NAME]) }}</p>
            </div>
        </HStack>
        <div class="h-1 bg-amber-800 bg-amber-stripe"></div>
    </VStack>
</template>