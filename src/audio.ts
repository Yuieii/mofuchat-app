export const audioContext = new AudioContext();

let keepAliveCalled = false;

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
}