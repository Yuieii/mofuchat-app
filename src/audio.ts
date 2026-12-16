import { Log } from "./logging";

export const audioContext = new AudioContext();

let keepAliveCalled = false;

const logger = Log.createLogger("AudioContext");

export function startAudioKeepAlive() {
    if (keepAliveCalled) return;
    keepAliveCalled = true;

    const oscillator = audioContext.createOscillator();
    oscillator.type = "sine";
    oscillator.frequency.value = 20;

    const gain = audioContext.createGain();
    gain.gain.value = 0.001;

    gain.connect(audioContext.destination);
    oscillator.connect(gain);

    oscillator.start();

    logger.log("Oscillator started to keep audio context alive");
}