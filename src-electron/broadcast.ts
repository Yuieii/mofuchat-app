class Shared<T> { 
    #buffer: T[] = [];
    #capacity: number;
    #resolvers: ((v: T) => void)[] = [];

    constructor(capacity: number) {
        this.#capacity = capacity;
    }

    get buffer() {
        return this.#buffer;
    }

    get resolvers() {
        return this.#resolvers;
    }

    insert(item: T) {
        // if (this.buffer.length + 1 >= this.#capacity) {
        //     this.buffer.splice(0, this.buffer.length - this.#capacity + 1);
        // }
        // this.buffer.push(item);

        const resolvers = this.#resolvers.splice(0, this.#resolvers.length);
        for (const resolver of resolvers) {
            resolver(item);
        }
    }
}

export class Sender<T> { 
    #shared: Shared<T>;

    constructor(shared: Shared<T>) {
        this.#shared = shared;
    }

    public subscribe(): Receiver<T> {
        return new Receiver(this.#shared);
    }

    public send(item: T) {
        this.#shared.insert(item);
    }
}

export class Receiver<T> { 
    #shared: Shared<T>;

    constructor(shared: Shared<T>) {
        this.#shared = shared;
    }

    recv(): Promise<T> {
        return new Promise((resolve, reject) => { 
            // let interval: NodeJS.Timeout | undefined;
            // interval = setInterval(() => {
            //     if (this.#shared.buffer.length > 0) {
            //         try {
            //             clearInterval(interval);
            //             const [item] = this.#shared.buffer.splice(0, 1);
            //             resolve(item);
            //         } catch (ex) {
            //             console.error("Error while recv:", ex);
            //         }
            //     }
            // }, 0);
            this.#shared.resolvers.push(resolve);
        });
    }
}

export function channel<T>(capacity: number): [sender: Sender<T>, receiver: Receiver<T>] {
    const shared = new Shared<T>(capacity);
    return [
        new Sender(shared),
        new Receiver(shared),
    ];
}