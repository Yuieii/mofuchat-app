<script setup lang="ts">
import { computed } from 'vue';
import { useTheme } from '../composables';

const { isLight } = useTheme();

const textColor = computed(() => isLight.value ? "text-accent-700" : "text-accent-300");
</script>

<template>

    <div class="divide-x-1 border-[#0002] grid grid-cols-subgrid col-span-8 rounded-lg text-xs"
    :class="isLight ? 'bg-white' : 'bg-accent-800'">
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 pl-5 gap-3">
            <!-- OnAir tag-->
            <span class="w-4 h-4 bg-red-500 rounded-full"></span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">Twitch</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">【 和朋朋工作臺 】｜恐遊募資條集滿感(哭)謝(了)｜委託開放中！｜雙平台直播｜掛台請幫我開5% :3｜!歌單 !dc !運勢 !星座+你的星座</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">宵野悠依</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">0:00:00</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">10</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">-</span>
        </div>
        <div class="border-[#0002] flex flex-row items-center px-3 py-1 gap-3">
            <span :class="[textColor, 'grow']">{{ $t("services.fields.followers") }} 1,000</span>
        </div>
    </div>

</template>