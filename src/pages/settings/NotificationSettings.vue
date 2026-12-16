<script setup lang="ts">
import { AppSelect } from '@/components/ui/select';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import VStack from '@/components/ui/view/VStack.vue';
import Button from '@/components/ui/widgets/Button.vue';
import Slider from '@/components/ui/widgets/Slider.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef } from '@/composables/config';
import { ConfigStore } from '@/stores/config';
import { ref, watch, WatchHandle, WatchSource } from 'vue';
import { useI18n } from 'vue-i18n';
import SettingsItemContainer from '@/components/ui/settings/SettingsItemContainer.vue';
import { useTheme } from '@/composables';
import { Backend } from '@/backend';
import SimpleAudioWaveform from '@/components/ui/widgets/SimpleAudioWaveform.vue';
import HStack from '@/components/ui/view/HStack.vue';
import { FontAwesome } from '@/components/ui/icons';

const { isLight } = useTheme();

const i18n = useI18n();

const mainSoundEnabled = makeConfigRef({
    getFromConfig(c) {
        return c.config.notification.sound.mainSound.enabled;
    },
    defaultValue() {
        return false;
    },
});

const mainSoundFile = makeConfigRef({
    getFromConfig(c) {
        return c.config.notification.sound.mainSound.file;
    },
    defaultValue() {
        return "" as string;
    },
});

const mainSoundVolume = makeConfigRef({
    getFromConfig(c) {
        return c.config.notification.sound.mainSound.volume;
    },
    defaultValue() {
        return 0.5;
    },
    debounce: true,
});

async function mainClearFile() {
    mainSoundFile.value = "";
}

async function showOpenFilePicker() {
    return await Backend.openFileDialog({
        title: i18n.t("settings.notification.chooseAudioFileTitle"),
        pickerMode: "media",
        filters: [
            {
                name: i18n.t("dialogs.file.formats.audio"),
                extensions: [
                    "ogg", "oga", "opus", "webm",
                    "mp3", "m4a", "flac",
                    "wav",
                ]
            }
        ]
    });
}

async function mainShowOpenFilePicker() {
    const path = await showOpenFilePicker();

    if (path) {
        mainSoundFile.value = path;
    }
}

const playingNodes: AudioBufferSourceNode[] = [];

let mainAudioBuffer: AudioBuffer | null = null;

const mainAudioData = ref<ArrayBuffer | undefined>(undefined);
const mainAudioSince = ref<number | undefined>(undefined);

const audioContext = new AudioContext();

const mainGain = audioContext.createGain();
mainGain.connect(audioContext.destination);

function playOneShot(buffer: AudioBuffer | null, gain: GainNode, onStart: () => void) {
    if (!buffer) return;

    playingNodes
        .filter(n => n.buffer === buffer)
        .forEach(n => n.stop());

    const node = audioContext.createBufferSource();
    node.buffer = buffer;
    node.connect(gain);
    node.addEventListener("ended", e => { 
        const index = playingNodes.indexOf(node);
        playingNodes.splice(index, 1);
    });
    node.start();
    onStart();

    playingNodes.push(node);
}

function now() {
    return performance.now();
}

watch(() => mainSoundFile.value, async path => { 
    const buffer = await (async () => {
        if (!path || path.trim().length === 0) {
            const response = await fetch("/assets/sounds/beep.wav");
            return await response.arrayBuffer();
        } else {
            return await Backend.readFile(path);
        }
    })();

    mainAudioData.value = buffer;

    const cloned = new ArrayBuffer(buffer.byteLength);
    new Uint8Array(cloned).set(new Uint8Array(buffer));

    const audioBuffer = await audioContext.decodeAudioData(cloned);
    mainAudioBuffer = audioBuffer;
}, {
    immediate: true
});

watch(() => mainSoundVolume.value, volume => { 
    mainGain.gain.value = Math.pow(volume, 2);
}, {
    immediate: true
});
</script>

<template>
    <SettingsGroup>
        <SettingsItem :label="$t('settings.notification.enabled')">
            <Switch class="mr-5" v-model="mainSoundEnabled" />
        </SettingsItem>
    </SettingsGroup>
    <KeepAlive>
        <SettingsGroup v-if="mainSoundEnabled">
            <SettingsItem :label="$t('settings.notification.main.file')">
                <HStack alignment="center" :spacing="2" class="mr-5">
                    <Button @click="mainClearFile()">{{ $t("general.actions.clear") }}</Button>
                    <Button @click="mainShowOpenFilePicker()">{{ $t("general.chooseFileButton") }}</Button>
                </HStack>
            </SettingsItem>
            <SettingsItemContainer>
                <VStack grow :spacing="2" class="py-2 text-xs max-w-full"
                    :class="isLight ? 'text-accent-600 fill-accent-600' : 'text-accent-100 fill-accent-100'">
                    <HStack class="max-w-full min-w-0 overflow-x-auto scrollbar-none px-5">
                        <HStack>
                            <span v-if="mainSoundFile">{{ mainSoundFile }}</span>
                            <span v-else>{{ $t("settings.notification.defaultSound") }}</span>
                        </HStack>
                    </HStack>

                    <HStack :spacing="3" class="px-5">
                        <Button @click="playOneShot(mainAudioBuffer, mainGain, () => mainAudioSince = now())">
                            <FontAwesome.Play class="w-4 fill-white" />
                        </Button>
                        <SimpleAudioWaveform :buffer="mainAudioData" :since="mainAudioSince" class="grow" />
                    </HStack>
                </VStack>
            </SettingsItemContainer>
            <SettingsItem :label="$t('settings.notification.main.volume')">
                <Slider :min="0" :max="1" :step="0.01" v-model="mainSoundVolume" class="mr-5 w-full" />
            </SettingsItem>
        </SettingsGroup>
    </KeepAlive>
</template>