import { AppContext } from "@/main.ts";
import { Prefs } from "@/prefs";
import type { Service } from "@frontend/stores/config";
import type { MofuComment } from "@frontend/stores/events";

export async function fetchCommentsFromMemory(context: AppContext): Promise<MofuComment[]> {
    return context.comments;
}

export async function deleteComment(context: AppContext) { 
    
}

export async function clearComments(context: AppContext) {

}

export async function checkSupportsUrl(context: AppContext, service: Service) {
    const adapter = await context.registry.resolve(service);
    if (!adapter) return false;

    return await adapter.canActivate(service);
}

export async function toggleChannel(context: AppContext, serviceId: string) { 
    const prefs = context.preferences;
    const service = prefs.config.services.find(s => s.id === serviceId);
    if (!service) {
        throw new Error("Invalid service ID");
    }

    const adapter = await context.registry.resolve(service);
    if (!adapter) {
        throw new Error("Unsupported URL");
    }

    if (!service.enabled) {
        await adapter.dispose(service);
        return;
    }

    if (!(await adapter.canActivate(service))) {
        console.warn("Cannot activate service:", serviceId);
        service.enabled = false;
        context.prefs.save(context);
        Prefs.invalidateFrontend(context);
        throw new Error("Invalid service config");
    }

    console.log("Activating service", serviceId);

    const tx = context.serviceTx;

    (async () => { 
        try {
            await adapter.run(service);
        } catch (err) { 
            tx.send({
                event: "serviceDisconnected",
                data: { id: serviceId }
            });

            console.error("Error while running adapter:", err);

            const prefs = context.preferences;
            const service = prefs.config.services.find(s => s.id === serviceId);
            if (!service) return;

            service.enabled = false;
            context.prefs.save(context);
            Prefs.invalidateFrontend(context);
        }
    })();
}