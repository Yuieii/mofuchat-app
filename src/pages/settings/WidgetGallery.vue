<script setup lang="ts">
import MofuChatIcon from "@/assets/mofuchat.svg?url&no-inline";
import EventCommentCreated from '@/components/events/EventCommentCreated.vue';
import CollapsedPanel from '@/components/ui/CollapsedPanel.vue';
import SettingsControl from '@/components/ui/settings/SettingsControl.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import { AppTooltip } from '@/components/ui/tooltip';
import HStack from "@/components/ui/view/HStack.vue";
import VStack from '@/components/ui/view/VStack.vue';
import ColorPicker from "@/components/ui/widgets/ColorPicker.vue";
import CommonInputContainer from "@/components/ui/widgets/CommonInputContainer.vue";
import Switch from "@/components/ui/widgets/Switch.vue";
import { MofuComment } from '@/stores/events';
import { computed, ref } from 'vue';

const always = computed(() => true);

const comment = ref<MofuComment>({
    service: "twitch",
    color: { r: 207, g: 66, b: 125 },
    id: "no-1",
    url: "",
    data: {
        origin: "",
        id: "test-1",
        profileImage: "/mofuchat.png",
        comment: "",
        nickname: "",
        hasGift: false,
        badges: [],
        displayName: "顯示名稱",
        name: "user_name",
        userId: "test-1",
        timestamp: "2026-12-19T00:00:00.000Z",
        notificationRenderers: [
            {
                type: "redeemable",
                image: {
                    type: "monochrome",
                    url: MofuChatIcon,
                },
                title: "哦",
                amount: 10,
                unit: "channelPoints",
            }
        ],
        renderers: [
            { type: "text", content: "bg-comment-bg-1" },
        ],
    }
});
</script>

<script setup lang="ts">
</script>

<template>
    <EventCommentCreated :comment />

    <SettingsGroup>
        <HStack alignment="center" :spacing="2" class="p-2 flex-wrap">
            <Switch />
            <CommonInputContainer>
                <input class="outline-none px-3 py-1" placeholder="Placeholder" />
            </CommonInputContainer>
            <ColorPicker />
        </HStack>
    </SettingsGroup>

    <SettingsGroup>
        <VStack :spacing="1" class="text-app-text px-2 py-1 text-sm">
            <span>text-app-text</span>

            <VStack :spacing="1" class="bg-surface-bg-1 rounded-xl border border-subtle-border-1 text-app-subtext px-2 py-1">
                <span>bg-surface-bg-1 / text-app-subtext</span>
                <VStack :spacing="1" class="bg-surface-bg-2 rounded-xl border border-subtle-border-2 text-app-text px-2 py-1">
                    <span>bg-surface-bg-2 / text-app-text</span>
                </VStack>
            </VStack>

            <CollapsedPanel label="bg-panel-bg-1" v-model="always">
                <VStack class="px-2 py-1">
                    <span>bg-panel-bg-2</span>
                </VStack>
            </CollapsedPanel>

            <VStack :spacing="1" class="bg-overlay-bg-1 rounded-xl border border-subtle-border-1 text-app-subtext px-2 py-1">
                <span>bg-overlay-bg-1 / text-app-subtext</span>
                <VStack :spacing="1" class="bg-overlay-bg-2 rounded-xl border border-subtle-border-2 text-app-text px-2 py-1">
                    <span>bg-overlay-bg-2 / text-app-text</span>
                </VStack>
            </VStack>

            <VStack :spacing="1" class="bg-subtle-bg-1 text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1">
                <span>bg-subtle-bg-1 / text-app-text</span>

                <VStack :spacing="1" class="bg-subtle-bg-2 text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1">
                    <span>bg-subtle-bg-2 / text-app-text</span>

                    <VStack :spacing="1" class="bg-subtle-bg-3 text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1">
                        <span>bg-subtle-bg-3 / text-app-text</span>

                        <VStack :spacing="1" class="bg-subtle-bg-4 text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1">
                            <span>bg-subtle-bg-4 / text-app-text</span>
                        </VStack>
                    </VStack>
                </VStack>
            </VStack>

            <VStack v-for="c in ['bg-subtle-bg-1', 'bg-subtle-bg-2', 'bg-subtle-bg-3', 'bg-subtle-bg-4']" :spacing="1" class="text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1" :class="c">
                <span>{{ c }} / text-app-text</span>
                <VStack :spacing="1" class="text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1" :class="c">
                    <span>{{ c }} / text-app-text</span>
                    <VStack :spacing="1" class="text-app-text px-2 py-1 text-sm rounded-xl border border-subtle-border-1" :class="c">
                        <span>{{ c }} / text-app-text</span>
                    </VStack>
                </VStack>
            </VStack>
        </VStack>
    </SettingsGroup>
</template>