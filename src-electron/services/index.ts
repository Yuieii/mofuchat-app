import { Service } from "@frontend/stores/config";
import { TwitchServiceAdapter } from "./twitch";
import { AppContext } from "@/main";

export interface IServiceAdapter {
    canHandle(service: Service): Promise<boolean>;
    canActivate(service: Service): Promise<boolean>;
    run(service: Service): Promise<void>;
    dispose(service: Service): Promise<void>;
    terminate(): Promise<void>;
}

export class AdapterRegistry {
    #adapters: IServiceAdapter[];

    constructor(context: AppContext) {
        this.#adapters = [
            new TwitchServiceAdapter(context)
        ];
    }

    get adapters() {
        return this.#adapters;
    }

    async resolve(service: Service): Promise<IServiceAdapter | undefined> {
        for (const adapter of this.#adapters) {
            if (await adapter.canHandle(service)) {
                return adapter;
            }
        }
    }
}