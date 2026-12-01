export class AsyncSemaphore {
    #queue = Promise.resolve();

    runExclusive<T>(fn: () => Promise<T>): Promise<T> {
        const task = this.#queue.then(fn);
        this.#queue = task.catch(() => { }).then(() => { });
        return task;
    }
}

export class AsyncMutex<T> {
    #value: T;
    #queue = Promise.resolve();

    constructor(value: T) {
        this.#value = value;
    }

    async tryRunExclusive<R = void>(fn: (getValue: () => T, setValue: (v: T) => void) => Promise<R>): Promise<R | undefined> { 
        const pending = Symbol("pending");
        const task = await Promise.race([Promise.resolve(pending), this.#queue]);
        if (task === pending) {
            return;
        }
        
        return fn(() => this.#value, v => this.#value = v);
    }

    runExclusive<R = void>(fn: (getValue: () => T, setValue: (v: T) => void) => Promise<R>): Promise<R> {
        const task = this.#queue.then(() => fn(() => this.#value, v => this.#value = v));
        this.#queue = task.catch(() => { }).then(() => { });
        return task;
    }
}
