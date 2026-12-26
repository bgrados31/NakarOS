// What repeats in the page: apps, steps, questions, figures, and what Nako says. In English; text.js says them in Spanish.
export const APPS = [
  ["files", "Files", "Your folders with their photos in sight", "Look inside a file without opening it, sort in columns, and undo what you moved by mistake."],
  ["gallery", "Gallery", "Your photos by date", "Albums, favorites, videos, and an editor to crop, straighten, and give light."],
  ["music", "Music", "Your songs, radio, and podcasts", "With covers and lyrics that follow the song."],
  ["player", "Player", "For everything that plays", "Video and music with a queue, subtitles, and picture adjustments."],
  ["documents", "Documents", "Read, sign, and organize PDFs", "Underline, write in the margin, and move pages around."],
  ["settings", "Settings", "The whole computer in one place", "In plain words, with a search box that understands you."],
];
export const ASK = [["clock", "Remind me in 20 minutes to water the plants"], ["rain", "Is it going to rain?"], ["study", "Let’s study for 25 minutes"], ["key", "Where did I leave the storage key?"], ["letter", "Write to Ana in a bottle"], ["music", "Put on some music"]];
export const STEPS = [
  ["Put it on a USB stick", "In Windows, use <a href=\"https://rufus.ie\">Rufus</a>: choose your USB stick and the file, press Start, and if it asks, pick “DD Image”. In Linux or Mac, <a href=\"https://etcher.balena.io\">balenaEtcher</a>. The USB stick is erased."],
  ["Start from the USB stick", "Restart pressing F12, F9, or Esc, and choose it. If the computer refuses, turn off <a href=\"{repo}/blob/main/docs/installer.md#starting-the-disc\">Secure Boot</a>."],
  ["Try it, and install it if you like it", "It opens without touching your disk. The installer asks a few questions and takes about ten minutes."],
];
export const QUESTIONS = [
  ["Does it erase Windows?", "Only if you ask it to. You can install it next to Windows, in its place, or on the whole disk. The installer tells you what will happen before it writes anything."],
  ["Do my programs work?", "Many have a version for Linux, and the Store suggests one when yours has none. Windows programs do not run directly. Many Windows games do, through Steam."],
  ["Is it ready for every day?", "It is the first public version. It has passed its tests on virtual computers, and we need to see it on many real ones. Start with a computer you can spare, or try it from the USB stick."],
  ["Why do I have to turn off Secure Boot?", "Because that check only accepts systems signed by Microsoft, and NakarOS is not signed yet. Windows works the same with it off, though a few games with anti-cheat ask for it. If Windows encrypts its disk with BitLocker, have its recovery key at hand first: it will ask for it once."],
  ["Does my graphics card work?", "Intel and AMD work from the start. For NVIDIA, the installer offers the maker’s own driver, and needs the internet to download it."],
  ["What does it cost?", "Nothing. It is free software: use it, study it, change it, and share it."],
];
// Measured on the Intel card: docs/performance-desktop.md
export const RACE = [["Control Center", 31], ["All your windows at once", 49], ["Start", 70]];
export const MEMORY = Math.round(158 * 1.048576), DISK = 8.3;      // what `tests/installer/run.sh OUTPUT tight` finds used on the disk
export const PAINTS = [["#ff6b4a", "Coral"], ["#1f8fb8", "Sea"], ["#7a5cff", "Violet"], ["#2f9e6b", "Seaweed"], ["#e0568f", "Pink"]];
// What Nako says while you read, and what it answers
export const LINES = {
  hello: "Hi! I’m Nako. Poke me, I don’t bite.", tickle: ["Hey!", "That tickles!", "Easy, that’s my good side", "Again? All right"], dizzy: "Stop, stop… everything is spinning",
  night: "Shh… good night", sun: "So much sun!", down: "Wheee!",
  why: "Go on, start it. Nothing breaks here.", apps: "Pick one from the dock. My favorite is Music.", fast: "When you play in full screen, I hold still.", saved: "Good as new!", painted: "This one suits me!", windows: "Your Windows stays where it is. I only ask it for some room.", friends: "Send Ana a color. Nobody can look at it on the way.",
  download: "All you need is a USB stick.", questions: "Any doubts? Poke me and ask.", got: "It’s on its way! Meanwhile, look for a USB stick.", copied: "Copied!",
  what: "What would you like to know?", home: "I’m off home. See you on the desktop!", close: "Close", leave: "Send Nako home", back: "Call Nako", poke: "Talk to Nako", copy: "Copy",
  boot: { menu: "Pick yesterday’s, and see what happens.", today: "Only a black screen. Restart it and pick yesterday’s.", yesterday: "Everything is as it was. Your files never moved." },
  ask: [["Will it erase Windows?", "Only if you ask me to. I can live next to it.", "#windows"], ["How do I install it?", "Download, USB stick, restart. The steps are here.", "#download"], ["Is it safe to try?", "From the USB stick I don’t touch your disk at all.", "#download"], ["Do a somersault", "", ""]],
  clock: "Done! I’ll tell you in 20 minutes: water the plants.", rain: "Yes, around five. Take the umbrella!", study: "I’ll read by your side. Notifications can wait 25 minutes.", key: "You told me: in the blue drawer.", letter: "Into the water it goes. Ana will find it on her beach.", music: "Here goes one I love!",
};
