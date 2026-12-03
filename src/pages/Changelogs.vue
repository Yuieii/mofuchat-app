<script setup lang="ts">
import { Backend } from '@/backend';
import ContainerFrame from '@/components/ContainerFrame.vue';
import TitleBar from '@/components/TitleBar.vue';
import MofuChatBrand from '@/components/ui/MofuChatBrand.vue';
import VStack from '@/components/ui/view/VStack.vue';
import { PRODUCT_NAME } from '@/constants';
import { watch } from 'vue';
import { useI18n } from 'vue-i18n';

const i18n = useI18n();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("menu.main.changelogs"));
}, {
    immediate: true
});
</script>

<style lang="scss" scoped>

@layer components {
    .version {
        font-size: 16px;
        color: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 30% / 1);
        //background: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 50% / 0.3);
        background: var(--color-accent-subtle-bg-2);
        width: 100vw;
        max-width: 650px;
        border-radius: calc(var(--spacing) * 3);
        margin-inline: calc(var(--spacing) * 5);
        padding-inline: calc(var(--spacing) * 7);
        padding-block: calc(var(--spacing) * 3);

        h1, h2, h3, h4, h5, h6 {
            font-weight: 900;
        }

        h1 {
            font-size: 1.25em;
        }

        h2 {
            font-size: 1.15em;
        }

        ul {
            display: flex;
            flex-direction: column;
            gap: calc(var(--spacing) * 1);
            list-style-type: disc;
            margin-left: calc(var(--spacing) * 5);

            &:where(:not(ul *)) {
                margin-block: calc(var(--spacing) * 1); 
            }

            ul {
                font-size: 90%;
                opacity: 70%;
                list-style: circle;
            }
        }
    }
}
</style>

<template>
    <ContainerFrame>
        <TitleBar />
        <VStack alignment="center" :spacing="4" class="shrink! py-5 overflow-auto text-accent-700 dark:text-accent-300">
            <div class="version">
                <h1><MofuChatBrand class="pb-2 pt-1" version="v26.1204.0" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>YouTube 平台實驗性支援    
                        <ul>
                            <li>僅有支援基本聊天室顯示，尚未支援會員、超級留言等功能</li>
                        </ul>
                    </li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UI: 修正某些地方未套用正確主色調的問題</li>
                </ul>
                <h2>調整</h2>
                <ul>
                    <li>UI: 切換暗色模式、主色調時，現在會在切換過程讓顏色漸變</li>
                </ul>
            </div>

            <div class="version">
                <h1><MofuChatBrand class="pb-2 pt-1" version="v26.1203.6" /></h1>
                <h2>修正</h2>
                <ul>
                    <li>Twitch: 修正斷線後沒有重新連線的問題</li>
                    <li>UX: 在 macOS 以外平台，關閉視窗現在會詢問是否關閉程式，而非常駐後台</li>
                    <li>UX: 現在不會讓多個 {{ PRODUCT_NAME }} 同時運行</li>
                    <li>UX: 現在可以直接透過程式更新本身</li>
                </ul>
            </div>
            
            <div class="version">
                <h1><MofuChatBrand class="pb-2 pt-1" version="v26.1203.0" /></h1>
                <ul>
                    <li>首次釋出封測</li>
                </ul>
            </div>
        </VStack>
    </ContainerFrame>
</template>