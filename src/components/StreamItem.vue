<script setup lang="ts">
import { computed } from "vue";
import { useTheme } from "@/composables";
import { ConfigStore } from "@/stores/config";
import TimerText from "@/components/ui/widgets/TimerText.vue";
import HStack from "./ui/view/HStack.vue";
import VStack from "./ui/view/VStack.vue";

interface StreamState {
    id: string;
    title?: string;
    loggedInAs?: string;
    liveSince?: Date;
    viewerCount?: number;
    followers?: number;
    onAir: boolean;
}

const { data } = defineProps<{
    data: StreamState
}>();

const service = computed(() => ConfigStore.config(c => c.services.find(s => s.id === data.id))!);

const { isLight, theme, isAccentTheme } = useTheme();

const textColor = computed(() => {
    return isLight.value ? "text-accent-700" : "text-accent-200";;
    
    // const defaultValue = isLight.value ? "text-accent-700" : "text-accent-200";
    // if (isAccentTheme.value) {
    //     return defaultValue;
    // }

    // switch (theme.value) {
    //     case "leonida":
    //         return "text-accent-700";
    //     default:
    //         return defaultValue;
    // }
});
</script>

<template>
    <div class="divide-x-1 border-[#0002] *:border-[#0002] grid grid-cols-subgrid col-span-8 rounded-lg text-xs bg-white dark:bg-accent-800">
        <HStack alignment="center" :spacing="3" class="px-3 py-1 pl-5">
            <!-- OnAir tag-->
            <span v-if="data.onAir" class="w-4 h-4 bg-red-500 rounded-full"></span>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span :class="[textColor, 'grow']">{{ service.name }}</span>
        </HStack>
        <HStack :spacing="3" class="px-3 py-1 overflow-x-auto scrollbar-none">
            <HStack alignment="center" grow>
                <span :class="[textColor, 'grow', 'select-text']">{{ data.title || '-' }}</span>
            </HStack>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span :class="[textColor, 'grow']">{{ data.loggedInAs ?? "-" }}</span>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span v-if="data.liveSince" :class="[textColor, 'grow']">
                <TimerText :since-time="data.liveSince" />
            </span>
            <span v-else :class="[textColor, 'grow']">-</span>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span :class="[textColor, 'grow']">{{ data.onAir ? data.viewerCount ?? '-' : '-' }}</span>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span :class="[textColor, 'grow']">-</span>
        </HStack>
        <HStack alignment="center" :spacing="3" class="px-3 py-1">
            <span :class="[textColor, 'grow', 'flex', 'flex-col']">
                <span v-if="data.followers">{{ $t("services.fields.followers") }} {{ $n(data.followers) }}</span>
            </span>
        </HStack>
    </div>

</template>