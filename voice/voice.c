// Nako's ear and voice: a thin layer over sherpa-onnx so Rust does not depend on its internal
// structs, which change from version to version. Everything runs on the computer.
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include <sherpa-onnx/c-api/c-api.h>

#define EXPORT __attribute__((visibility("default")))
#define RATE 16000

// `locale` is the one to be heard: "es" or "en"
EXPORT const void *nv_ear(const char *hears, const char *writes, const char *tokens, const char *locale, int threads) {
  SherpaOnnxOfflineRecognizerConfig c;
  memset(&c, 0, sizeof c);
  c.feat_config.sample_rate = RATE;
  c.feat_config.feature_dim = 80;
  c.model_config.canary.encoder = hears;
  c.model_config.canary.decoder = writes;
  c.model_config.canary.src_lang = locale;
  c.model_config.canary.tgt_lang = locale;
  c.model_config.canary.use_pnc = 1;
  c.model_config.tokens = tokens;
  c.model_config.num_threads = threads;
  c.model_config.provider = "cpu";
  c.decoding_method = "greedy_search";
  return SherpaOnnxCreateOfflineRecognizer(&c);
}

EXPORT void nv_ear_end(const void *o) { SherpaOnnxDestroyOfflineRecognizer(o); }

// Writes what it hears into `output` and returns how many chars (bytes) it is; -1 on failure
EXPORT int nv_write(const void *o, const float *sound, int n, char *output, int fits) {
  const SherpaOnnxOfflineStream *s = SherpaOnnxCreateOfflineStream(o);
  if (!s) return -1;
  SherpaOnnxAcceptWaveformOffline(s, RATE, sound, n);
  SherpaOnnxDecodeOfflineStream(o, s);
  const SherpaOnnxOfflineRecognizerResult *r = SherpaOnnxGetOfflineStreamResult(s);
  int sofar = -1;
  if (r && r->text) {
    sofar = (int)strlen(r->text);
    if (sofar > fits) sofar = fits;
    memcpy(output, r->text, sofar);
  }
  if (r) SherpaOnnxDestroyOfflineRecognizerResult(r);
  SherpaOnnxDestroyOfflineStream(s);
  return sofar;
}

// Distinguishes speech from noise: `silence` is how long silence must last to end the phrase
EXPORT const void *nv_attentive(const char *model, float silence, float maximum) {
  SherpaOnnxVadModelConfig c;
  memset(&c, 0, sizeof c);
  c.silero_vad.model = model;
  c.silero_vad.threshold = 0.5f;
  c.silero_vad.min_silence_duration = silence;
  c.silero_vad.min_speech_duration = 0.2f;
  c.silero_vad.window_size = 512;
  c.silero_vad.max_speech_duration = maximum;
  c.sample_rate = RATE;
  c.num_threads = 1;
  c.provider = "cpu";
  return SherpaOnnxCreateVoiceActivityDetector(&c, maximum + 5);
}

EXPORT void nv_attentive_end(const void *v) { SherpaOnnxDestroyVoiceActivityDetector(v); }
EXPORT void nv_attentive_clean(const void *v) { SherpaOnnxVoiceActivityDetectorReset(v); SherpaOnnxVoiceActivityDetectorClear(v); }

// Feeds audio (512 samples at a time) and reports whether someone is speaking right now
EXPORT int nv_attentive_hear(const void *v, const float *sound, int n) {
  SherpaOnnxVoiceActivityDetectorAcceptWaveform(v, sound, n);
  return SherpaOnnxVoiceActivityDetectorDetected(v);
}

// If a phrase has finished, where it started (in samples from the start) and how long it lasts; 0 if none
EXPORT int nv_attentive_phrase(const void *v, int *from) {
  if (SherpaOnnxVoiceActivityDetectorEmpty(v)) return 0;
  const SherpaOnnxSpeechSegment *f = SherpaOnnxVoiceActivityDetectorFront(v);
  int n = f ? f->n : 0;
  if (f) { *from = f->start; SherpaOnnxDestroySpeechSegment(f); }
  SherpaOnnxVoiceActivityDetectorPop(v);
  return n;
}

EXPORT const void *nv_voice(const char *model, const char *tokens, const char *data, int threads) {
  SherpaOnnxOfflineTtsConfig c;
  memset(&c, 0, sizeof c);
  c.model.vits.model = model;
  c.model.vits.tokens = tokens;
  c.model.vits.data_dir = data;
  c.model.vits.noise_scale = 0.667f;
  c.model.vits.noise_scale_w = 0.8f;
  c.model.vits.length_scale = 1.0f;
  c.model.num_threads = threads;
  c.model.provider = "cpu";
  c.max_num_sentences = 1;
  c.silence_scale = 0.2f;
  return SherpaOnnxCreateOfflineTts(&c);
}

EXPORT void nv_voice_end(const void *t) { SherpaOnnxDestroyOfflineTts(t); }

// Reads `utterance`; free the sound with nv_free
EXPORT float *nv_say(const void *t, const char *utterance, float speed, int *n, int *rate) {
  SherpaOnnxGenerationConfig c;
  memset(&c, 0, sizeof c);
  c.speed = speed;
  c.silence_scale = 0.2f;
  const SherpaOnnxGeneratedAudio *a = SherpaOnnxOfflineTtsGenerateWithConfig(t, utterance, &c, NULL, NULL);
  if (!a) return NULL;
  float *s = malloc(sizeof(float) * (a->n > 0 ? a->n : 1));
  if (s) { memcpy(s, a->samples, sizeof(float) * a->n); *n = a->n; *rate = a->sample_rate; }
  SherpaOnnxDestroyOfflineTtsGeneratedAudio(a);
  return s;
}
EXPORT void nv_free(float *s) { free(s); }
