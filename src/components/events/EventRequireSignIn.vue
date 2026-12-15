<script setup lang="ts">
import type { MofuEventTypeLookup } from "@/stores/events";
import { AppTooltip } from "../ui/tooltip/index.ts";
import { Backend } from "@/backend/index.ts";
import CollapsedPanel from "../ui/CollapsedPanel.vue";
import VStack from "../ui/view/VStack.vue";

const { data } = defineProps<{
    data: MofuEventTypeLookup["requiresSignIn"]
}>();

function getServiceName() {
    switch (data.platform) {
        case "twitch":
            return "Twitch";

        default:
            return data.platform;
    }
}

async function openBrowser() {
    try {
        await Backend.openUrl(data.url);
    } catch (ex) {
        console.error(ex);
    }
}
</script>

<template>
    <CollapsedPanel>
        <template #label>
            {{ $t("events.requiresSignIn.heading", [getServiceName()]) }}
        </template>

        <VStack class="px-3 py-1 text-sm">
            <template v-if="!data.code">
                <i18n-t keypath="events.requiresSignIn.message" tag="span">
                    請點擊<AppTooltip.Root>
                        <AppTooltip.Activator>
                            <span @click="openBrowser()" class="underline cursor-pointer">{{ $t("events.requiresSignIn.link") }}</span>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ data.url }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>至登入網頁。
                </i18n-t>
            </template>
            <template v-else>
                <i18n-t keypath="events.requiresSignIn.messageWithCode" tag="span">
                    <AppTooltip.Root>
                        <AppTooltip.Activator>
                            <span @click="openBrowser()" class="underline cursor-pointer">{{ $t("events.requiresSignIn.link") }}</span>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ data.url }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>
                </i18n-t>
                <span class="select-text text-2xl">{{ data.code }}</span>
            </template>
        </VStack>
    </CollapsedPanel>
</template>
