<script setup lang="ts">
import FallbackView from '@/components/FallbackView.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import VStack from '@/components/ui/view/VStack.vue';
import CommonInputContainer from '@/components/ui/widgets/CommonInputContainer.vue';
import { makeConfigRef } from '@/composables/config';

const excludedUsers = makeConfigRef({
    getFromConfig(c) {
        return c.config.comment.excludeUser;
    },
    defaultValue() {
        return ""
    },
});
</script>

<template>
    <SettingsGroup :label="$t('settings.comments.excludedUser')">
        <CommonInputContainer class="border-none">
            <textarea class="font-mono px-5 py-3 outline-none" v-model="excludedUsers"></textarea>
        </CommonInputContainer>
    </SettingsGroup>
</template>