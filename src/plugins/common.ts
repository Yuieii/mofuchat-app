import { Plugin } from "vue";

export function definePlugin<Options = any[], P extends unknown[] = Options extends unknown[] ? Options : [Options]>(plugin: Plugin<Options, P>): Plugin<Options, P> {
    return plugin;
}