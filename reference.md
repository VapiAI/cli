# Vapi API CLI Reference

Full command reference for `vapi`.

## Commands

- [`vapi analytics`](#vapi-analytics)
- [`vapi assistants`](#vapi-assistants)
- [`vapi board`](#vapi-board)
- [`vapi calls`](#vapi-calls)
- [`vapi campaigns`](#vapi-campaigns)
- [`vapi chats`](#vapi-chats)
- [`vapi eval`](#vapi-eval)
- [`vapi files`](#vapi-files)
- [`vapi insight`](#vapi-insight)
- [`vapi observability-scorecard`](#vapi-observability-scorecard)
- [`vapi phone-numbers`](#vapi-phone-numbers)
- [`vapi provider-resources`](#vapi-provider-resources)
- [`vapi sessions`](#vapi-sessions)
- [`vapi simulation-personalities`](#vapi-simulation-personalities)
- [`vapi simulation-runs`](#vapi-simulation-runs)
- [`vapi simulation-scenarios`](#vapi-simulation-scenarios)
- [`vapi simulation-suites`](#vapi-simulation-suites)
- [`vapi simulations`](#vapi-simulations)
- [`vapi squads`](#vapi-squads)
- [`vapi structured-outputs`](#vapi-structured-outputs)
- [`vapi tools`](#vapi-tools)
- [`vapi traffic-allocations`](#vapi-traffic-allocations)

---

### `vapi analytics`

#### `vapi analytics get`

Runs one or more metric queries against call or subscription data using the requested time range, groupings, and aggregate operations.

`POST /analytics`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--queries` | `object[]` | Yes | This is the list of metric queries you want to perform. |

---

### `vapi assistants`

#### `vapi assistants create`

Creates a reusable assistant configuration containing the model, voice, transcriber, tools, prompts, and call behavior.

`POST /assistant`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--analysis-plan.structured-data-plan` | `object` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--analysis-plan.structured-data-plan.enabled` | `boolean` | No | This determines whether structured data is generated and stored in `call.analysis.structuredData`. Defaults to false.

Usage:
- If you want to extract structured data, set this to true and provide a `schema`.

@default false |
| `--analysis-plan.structured-data-plan.messages` | `object[]` | No | These are the messages used to generate the structured data.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert data extractor. You will be given a transcript of a call. Extract structured data per the JSON Schema. DO NOT return anything except the structured data.\n\nJson Schema:\\n{{schema}}\n\nOnly respond with the JSON."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: the transcript of the call from `call.artifact.transcript`- {{systemPrompt}}: the system prompt of the call from `assistant.model.messages[type=system].content`- {{messages}}: the messages of the call from `assistant.model.messages`- {{schema}}: the schema of the structured data from `structuredDataPlan.schema`- {{endedReason}}: the ended reason of the call from `call.endedReason` |
| `--analysis-plan.structured-data-plan.schema` | `string` | No | This is the schema of the structured data. The output is stored in `call.analysis.structuredData`.

Complete guide on JSON Schema can be found [here](https://ajv.js.org/json-schema.html#json-data-type). |
| `--analysis-plan.structured-data-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.structuredData` will be empty.

Usage:
- To guarantee the structured data is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--analysis-plan.success-evaluation-plan` | `object` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--analysis-plan.success-evaluation-plan.enabled` | `boolean` | No | This determines whether a success evaluation is generated and stored in `call.analysis.successEvaluation`. Defaults to true.

Usage:
- If you want to disable the success evaluation, set this to false.

@default true |
| `--analysis-plan.success-evaluation-plan.messages` | `object[]` | No | These are the messages used to generate the success evaluation.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert call evaluator. You will be given a transcript of a call and the system prompt of the AI participant. Determine if the call was successful based on the objectives inferred from the system prompt. DO NOT return anything except the result.\n\nRubric:\\n{{rubric}}\n\nOnly respond with the result."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n"
  },
  {
    "role": "user",
    "content": "Here was the system prompt of the call:\n\n{{systemPrompt}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: the transcript of the call from `call.artifact.transcript`- {{systemPrompt}}: the system prompt of the call from `assistant.model.messages[type=system].content`- {{messages}}: the messages of the call from `assistant.model.messages`- {{rubric}}: the rubric of the success evaluation from `successEvaluationPlan.rubric`- {{endedReason}}: the ended reason of the call from `call.endedReason` |
| `--analysis-plan.success-evaluation-plan.rubric` | `NumericScale | DescriptiveScale | Checklist | Matrix | PercentageScale | LikertScale | AutomaticRubric | PassFail` | No | This enforces the rubric of the evaluation. The output is stored in `call.analysis.successEvaluation`.

Options include:
- 'NumericScale': A scale of 1 to 10.
- 'DescriptiveScale': A scale of Excellent, Good, Fair, Poor.
- 'Checklist': A checklist of criteria and their status.
- 'Matrix': A grid that evaluates multiple criteria across different performance levels.
- 'PercentageScale': A scale of 0% to 100%.
- 'LikertScale': A scale of Strongly Agree, Agree, Neutral, Disagree, Strongly Disagree.
- 'AutomaticRubric': Automatically break down evaluation into several criteria, each with its own score.
- 'PassFail': A simple 'true' if call passed, 'false' if not.

Default is 'PassFail'. |
| `--analysis-plan.success-evaluation-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.successEvaluation` will be empty.

Usage:
- To guarantee the success evaluation is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--analysis-plan.summary-plan` | `object` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--analysis-plan.summary-plan.enabled` | `boolean` | No | This determines whether a summary is generated and stored in `call.analysis.summary`. Defaults to true.

Usage:
- If you want to disable the summary, set this to false.

@default true |
| `--analysis-plan.summary-plan.messages` | `object[]` | No | These are the messages used to generate the summary.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert note-taker. You will be given a transcript of a call. Summarize the call in 2-3 sentences. DO NOT return anything except the summary."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: The transcript of the call from `call.artifact.transcript` 
- {{systemPrompt}}: The system prompt of the call from `assistant.model.messages[type=system].content` 
- {{messages}}: The messages of the call from `assistant.model.messages` 
- {{endedReason}}: The ended reason of the call from `call.endedReason` |
| `--analysis-plan.summary-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.summary` will be empty.

Usage:
- To guarantee the summary is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--artifact-plan.transcript-plan` | `object` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--artifact-plan.transcript-plan.assistant-name` | `string` | No | This is the name of the assistant in the transcript. Defaults to 'AI'.

Usage:
- If you want to change the name of the assistant in the transcript, set this. Example, here is what the transcript would look like with `assistantName` set to 'Buyer':
```
User: Hello, how are you?
Buyer: I'm fine.
User: Do you want to buy a car?
Buyer: No.
```

@default 'AI' |
| `--artifact-plan.transcript-plan.enabled` | `boolean` | No | This determines whether the transcript is stored in `call.artifact.transcript`. Defaults to true.

@default true |
| `--artifact-plan.transcript-plan.user-name` | `string` | No | This is the name of the user in the transcript. Defaults to 'User'.

Usage:
- If you want to change the name of the user in the transcript, set this. Example, here is what the transcript would look like with `userName` set to 'Seller':
```
Seller: Hello, how are you?
AI: I'm fine.
Seller: Do you want to buy a car?
AI: No.
```

@default 'User' |
| `--artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--background-speech-denoising-plan.fourier-denoising-plan` | `object` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--background-speech-denoising-plan.fourier-denoising-plan.baseline-offset-db` | `number` | No | How far below the rolling baseline to filter audio, in dB.
Lower values (e.g., -10) are more aggressive, higher values (e.g., -20) are more conservative. |
| `--background-speech-denoising-plan.fourier-denoising-plan.baseline-percentile` | `number` | No | Percentile to use for baseline calculation (1-99).
Higher percentiles (e.g., 85) focus on louder speech, lower percentiles (e.g., 50) include quieter speech. |
| `--background-speech-denoising-plan.fourier-denoising-plan.enabled` | `boolean` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected. |
| `--background-speech-denoising-plan.fourier-denoising-plan.media-detection-enabled` | `boolean` | No | Whether automatic media detection is enabled. When enabled, the filter will automatically
detect consistent background TV/music/radio and switch to more aggressive filtering settings.
Only applies when enabled is true. |
| `--background-speech-denoising-plan.fourier-denoising-plan.static-threshold` | `number` | No | Static threshold in dB used as fallback when no baseline is established. |
| `--background-speech-denoising-plan.fourier-denoising-plan.window-size-ms` | `number` | No | Rolling window size in milliseconds for calculating the audio baseline.
Larger windows adapt more slowly but are more stable. |
| `--background-speech-denoising-plan.smart-denoising-plan` | `object` | No | Whether smart denoising using Krisp is enabled. |
| `--background-speech-denoising-plan.smart-denoising-plan.enabled` | `boolean` | No | Whether smart denoising using Krisp is enabled. |
| `--background-speech-denoising-plan.smart-denoising-plan.intensity` | `number` | No | Intensity of the applied noise suppression, in the range [0, 100].
- 0 indicates no noise suppression (audio passes through Krisp unchanged).
- 100 indicates full noise suppression and is the historical default.
Lower values are gentler; useful for narrowband telephony audio where
aggressive suppression can over-attenuate brief or quiet user utterances.

Per-call intensity is in beta, rolling out to select organizations and
regions. Where it is not available, or the intensity-aware denoiser cannot
be reached for a call, the standard denoiser runs at full suppression
(100) whatever this is set to, so 0 does not turn suppression off there;
set `enabled` to false for that. If the standard denoiser cannot be
reached either, the call's audio passes through without smart denoising.

@default 100 |
| `--client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--compliance-plan` | `object` | No | Compliance settings for the assistant, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--compliance-plan.security-filter-plan` | `object` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--compliance-plan.security-filter-plan.enabled` | `boolean` | No | Whether the security filter is enabled.
@default false |
| `--compliance-plan.security-filter-plan.filters` | `object[]` | No | Array of security filter types to apply.
If array is not empty, only those security filters are run. |
| `--compliance-plan.security-filter-plan.mode` | `sanitize | reject | replace` | No | Mode of operation when a security threat is detected.
- 'sanitize': Remove or replace the threatening content
- 'reject': Replace the entire transcript with replacement text
- 'replace': Replace threatening patterns with replacement text
@default 'sanitize' |
| `--compliance-plan.security-filter-plan.replacement-text` | `string` | No | Text to use when replacing filtered content.
@default '[FILTERED]' |
| `--credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input during calls. |
| `--keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--model` | `string` | No | These are the options for the assistant's LLM. |
| `--model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--server.backoff-plan` | `object` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--server.backoff-plan.base-delay-seconds` | `number` | No | Base delay in seconds. For fixed backoff, this is the delay between retries. For exponential backoff, this is the initial delay. |
| `--server.backoff-plan.excluded-status-codes` | `object[]` | No | HTTP status codes that should not trigger a retry. By default, any non-2xx status code not listed here can be retried. |
| `--server.backoff-plan.max-retries` | `integer` | No | Total number of attempts, including the first request. For example, `3` sends the request up to 3 times. Values of `0` and `1` both send it once, with no retries. Defaults to 0. |
| `--server.backoff-plan.type` | `fixed | exponential | ` | No | This is the type of backoff plan to use. Defaults to fixed.

@default fixed |
| `--server.credential-id` | `string` | No | The credential ID for server authentication |
| `--server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--server.url` | `string` | No | This is where the request will be sent. |
| `--server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--start-speaking-plan.transcription-endpointing-plan` | `object` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--start-speaking-plan.transcription-endpointing-plan.on-no-punctuation-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending without punctuation before sending a request to the model. Defaults to 1.5.

This setting exists to catch the cases where the transcriber was not confident enough to punctuate the transcription, but the customer is done and has been silent for a long time.

@default 1.5 |
| `--start-speaking-plan.transcription-endpointing-plan.on-number-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending with a number before sending a request to the model. Defaults to 0.4.

This setting exists because the transcriber will sometimes punctuate the transcription ending with a number, even though the customer hasn't uttered the full number. This happens commonly for long numbers when the customer reads the number in chunks.

@default 0.5 |
| `--start-speaking-plan.transcription-endpointing-plan.on-punctuation-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending with punctuation before sending a request to the model. Defaults to 0.1.

This setting exists because the transcriber punctuates the transcription when it's more confident that customer has completed a thought.

@default 0.1 |
| `--start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--voice` | `string` | No | These are the options for the assistant's voice. |
| `--voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |

#### `vapi assistants delete`

Delete Assistant

`DELETE /assistant/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the assistant. |

#### `vapi assistants get`

Get Assistant

`GET /assistant/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the assistant. |

#### `vapi assistants list`

Returns assistants for the authenticated organization. Filter results by creation or update timestamps and limit the number returned.

`GET /assistant`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi assistants update`

Updates the specified fields of the assistant identified by its ID.

`PATCH /assistant/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the assistant. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--analysis-plan.structured-data-plan` | `object` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--analysis-plan.structured-data-plan.enabled` | `boolean` | No | This determines whether structured data is generated and stored in `call.analysis.structuredData`. Defaults to false.

Usage:
- If you want to extract structured data, set this to true and provide a `schema`.

@default false |
| `--analysis-plan.structured-data-plan.messages` | `object[]` | No | These are the messages used to generate the structured data.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert data extractor. You will be given a transcript of a call. Extract structured data per the JSON Schema. DO NOT return anything except the structured data.\n\nJson Schema:\\n{{schema}}\n\nOnly respond with the JSON."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: the transcript of the call from `call.artifact.transcript`- {{systemPrompt}}: the system prompt of the call from `assistant.model.messages[type=system].content`- {{messages}}: the messages of the call from `assistant.model.messages`- {{schema}}: the schema of the structured data from `structuredDataPlan.schema`- {{endedReason}}: the ended reason of the call from `call.endedReason` |
| `--analysis-plan.structured-data-plan.schema` | `string` | No | This is the schema of the structured data. The output is stored in `call.analysis.structuredData`.

Complete guide on JSON Schema can be found [here](https://ajv.js.org/json-schema.html#json-data-type). |
| `--analysis-plan.structured-data-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.structuredData` will be empty.

Usage:
- To guarantee the structured data is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--analysis-plan.success-evaluation-plan` | `object` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--analysis-plan.success-evaluation-plan.enabled` | `boolean` | No | This determines whether a success evaluation is generated and stored in `call.analysis.successEvaluation`. Defaults to true.

Usage:
- If you want to disable the success evaluation, set this to false.

@default true |
| `--analysis-plan.success-evaluation-plan.messages` | `object[]` | No | These are the messages used to generate the success evaluation.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert call evaluator. You will be given a transcript of a call and the system prompt of the AI participant. Determine if the call was successful based on the objectives inferred from the system prompt. DO NOT return anything except the result.\n\nRubric:\\n{{rubric}}\n\nOnly respond with the result."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n"
  },
  {
    "role": "user",
    "content": "Here was the system prompt of the call:\n\n{{systemPrompt}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: the transcript of the call from `call.artifact.transcript`- {{systemPrompt}}: the system prompt of the call from `assistant.model.messages[type=system].content`- {{messages}}: the messages of the call from `assistant.model.messages`- {{rubric}}: the rubric of the success evaluation from `successEvaluationPlan.rubric`- {{endedReason}}: the ended reason of the call from `call.endedReason` |
| `--analysis-plan.success-evaluation-plan.rubric` | `NumericScale | DescriptiveScale | Checklist | Matrix | PercentageScale | LikertScale | AutomaticRubric | PassFail` | No | This enforces the rubric of the evaluation. The output is stored in `call.analysis.successEvaluation`.

Options include:
- 'NumericScale': A scale of 1 to 10.
- 'DescriptiveScale': A scale of Excellent, Good, Fair, Poor.
- 'Checklist': A checklist of criteria and their status.
- 'Matrix': A grid that evaluates multiple criteria across different performance levels.
- 'PercentageScale': A scale of 0% to 100%.
- 'LikertScale': A scale of Strongly Agree, Agree, Neutral, Disagree, Strongly Disagree.
- 'AutomaticRubric': Automatically break down evaluation into several criteria, each with its own score.
- 'PassFail': A simple 'true' if call passed, 'false' if not.

Default is 'PassFail'. |
| `--analysis-plan.success-evaluation-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.successEvaluation` will be empty.

Usage:
- To guarantee the success evaluation is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--analysis-plan.summary-plan` | `object` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--analysis-plan.summary-plan.enabled` | `boolean` | No | This determines whether a summary is generated and stored in `call.analysis.summary`. Defaults to true.

Usage:
- If you want to disable the summary, set this to false.

@default true |
| `--analysis-plan.summary-plan.messages` | `object[]` | No | These are the messages used to generate the summary.

@default: ```
[
  {
    "role": "system",
    "content": "You are an expert note-taker. You will be given a transcript of a call. Summarize the call in 2-3 sentences. DO NOT return anything except the summary."
  },
  {
    "role": "user",
    "content": "Here is the transcript:\n\n{{transcript}}\n\n. Here is the ended reason of the call:\n\n{{endedReason}}\n\n"
  }
]```

You can customize by providing any messages you want.

Here are the template variables available:
- {{transcript}}: The transcript of the call from `call.artifact.transcript` 
- {{systemPrompt}}: The system prompt of the call from `assistant.model.messages[type=system].content` 
- {{messages}}: The messages of the call from `assistant.model.messages` 
- {{endedReason}}: The ended reason of the call from `call.endedReason` |
| `--analysis-plan.summary-plan.timeout-seconds` | `number` | No | This is how long the request is tried before giving up. When request times out, `call.analysis.summary` will be empty.

Usage:
- To guarantee the summary is generated, set this value high. Note, this will delay the end of call report in cases where model is slow to respond.

@default 5 seconds |
| `--artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--artifact-plan.transcript-plan` | `object` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--artifact-plan.transcript-plan.assistant-name` | `string` | No | This is the name of the assistant in the transcript. Defaults to 'AI'.

Usage:
- If you want to change the name of the assistant in the transcript, set this. Example, here is what the transcript would look like with `assistantName` set to 'Buyer':
```
User: Hello, how are you?
Buyer: I'm fine.
User: Do you want to buy a car?
Buyer: No.
```

@default 'AI' |
| `--artifact-plan.transcript-plan.enabled` | `boolean` | No | This determines whether the transcript is stored in `call.artifact.transcript`. Defaults to true.

@default true |
| `--artifact-plan.transcript-plan.user-name` | `string` | No | This is the name of the user in the transcript. Defaults to 'User'.

Usage:
- If you want to change the name of the user in the transcript, set this. Example, here is what the transcript would look like with `userName` set to 'Seller':
```
Seller: Hello, how are you?
AI: I'm fine.
Seller: Do you want to buy a car?
AI: No.
```

@default 'User' |
| `--artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--background-speech-denoising-plan.fourier-denoising-plan` | `object` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--background-speech-denoising-plan.fourier-denoising-plan.baseline-offset-db` | `number` | No | How far below the rolling baseline to filter audio, in dB.
Lower values (e.g., -10) are more aggressive, higher values (e.g., -20) are more conservative. |
| `--background-speech-denoising-plan.fourier-denoising-plan.baseline-percentile` | `number` | No | Percentile to use for baseline calculation (1-99).
Higher percentiles (e.g., 85) focus on louder speech, lower percentiles (e.g., 50) include quieter speech. |
| `--background-speech-denoising-plan.fourier-denoising-plan.enabled` | `boolean` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected. |
| `--background-speech-denoising-plan.fourier-denoising-plan.media-detection-enabled` | `boolean` | No | Whether automatic media detection is enabled. When enabled, the filter will automatically
detect consistent background TV/music/radio and switch to more aggressive filtering settings.
Only applies when enabled is true. |
| `--background-speech-denoising-plan.fourier-denoising-plan.static-threshold` | `number` | No | Static threshold in dB used as fallback when no baseline is established. |
| `--background-speech-denoising-plan.fourier-denoising-plan.window-size-ms` | `number` | No | Rolling window size in milliseconds for calculating the audio baseline.
Larger windows adapt more slowly but are more stable. |
| `--background-speech-denoising-plan.smart-denoising-plan` | `object` | No | Whether smart denoising using Krisp is enabled. |
| `--background-speech-denoising-plan.smart-denoising-plan.enabled` | `boolean` | No | Whether smart denoising using Krisp is enabled. |
| `--background-speech-denoising-plan.smart-denoising-plan.intensity` | `number` | No | Intensity of the applied noise suppression, in the range [0, 100].
- 0 indicates no noise suppression (audio passes through Krisp unchanged).
- 100 indicates full noise suppression and is the historical default.
Lower values are gentler; useful for narrowband telephony audio where
aggressive suppression can over-attenuate brief or quiet user utterances.

Per-call intensity is in beta, rolling out to select organizations and
regions. Where it is not available, or the intensity-aware denoiser cannot
be reached for a call, the standard denoiser runs at full suppression
(100) whatever this is set to, so 0 does not turn suppression off there;
set `enabled` to false for that. If the standard denoiser cannot be
reached either, the call's audio passes through without smart denoising.

@default 100 |
| `--client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--compliance-plan` | `object` | No | Compliance settings for the assistant, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--compliance-plan.security-filter-plan` | `object` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--compliance-plan.security-filter-plan.enabled` | `boolean` | No | Whether the security filter is enabled.
@default false |
| `--compliance-plan.security-filter-plan.filters` | `object[]` | No | Array of security filter types to apply.
If array is not empty, only those security filters are run. |
| `--compliance-plan.security-filter-plan.mode` | `sanitize | reject | replace` | No | Mode of operation when a security threat is detected.
- 'sanitize': Remove or replace the threatening content
- 'reject': Replace the entire transcript with replacement text
- 'replace': Replace threatening patterns with replacement text
@default 'sanitize' |
| `--compliance-plan.security-filter-plan.replacement-text` | `string` | No | Text to use when replacing filtered content.
@default '[FILTERED]' |
| `--credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input during calls. |
| `--keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--model` | `string` | No | These are the options for the assistant's LLM. |
| `--model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--server.backoff-plan` | `object` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--server.backoff-plan.base-delay-seconds` | `number` | No | Base delay in seconds. For fixed backoff, this is the delay between retries. For exponential backoff, this is the initial delay. |
| `--server.backoff-plan.excluded-status-codes` | `object[]` | No | HTTP status codes that should not trigger a retry. By default, any non-2xx status code not listed here can be retried. |
| `--server.backoff-plan.max-retries` | `integer` | No | Total number of attempts, including the first request. For example, `3` sends the request up to 3 times. Values of `0` and `1` both send it once, with no retries. Defaults to 0. |
| `--server.backoff-plan.type` | `fixed | exponential | ` | No | This is the type of backoff plan to use. Defaults to fixed.

@default fixed |
| `--server.credential-id` | `string` | No | The credential ID for server authentication |
| `--server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--server.url` | `string` | No | This is where the request will be sent. |
| `--server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--start-speaking-plan.transcription-endpointing-plan` | `object` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--start-speaking-plan.transcription-endpointing-plan.on-no-punctuation-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending without punctuation before sending a request to the model. Defaults to 1.5.

This setting exists to catch the cases where the transcriber was not confident enough to punctuate the transcription, but the customer is done and has been silent for a long time.

@default 1.5 |
| `--start-speaking-plan.transcription-endpointing-plan.on-number-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending with a number before sending a request to the model. Defaults to 0.4.

This setting exists because the transcriber will sometimes punctuate the transcription ending with a number, even though the customer hasn't uttered the full number. This happens commonly for long numbers when the customer reads the number in chunks.

@default 0.5 |
| `--start-speaking-plan.transcription-endpointing-plan.on-punctuation-seconds` | `number` | No | The minimum number of seconds to wait after transcription ending with punctuation before sending a request to the model. Defaults to 0.1.

This setting exists because the transcriber punctuates the transcription when it's more confident that customer has completed a thought.

@default 0.1 |
| `--start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--voice` | `string` | No | These are the options for the assistant's voice. |
| `--voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |

---

### `vapi board`

#### `vapi board create`

Create Board

`POST /reporting/board`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--items` | `string[]` | No | This is the contents of the Board, which is an array of objects defining the type, contents, and position of the widgets on the Board. |
| `--layout` | `object` | No | This is the layout of the Board. |
| `--layout.columns` | `number` | Yes | This is the number of columns in the Board.
For now, it is fixed to 6. |
| `--name` | `string` | Yes | This is the name of the Board. |
| `--time-range-override` | `object` | No | This is the timerange override for the board.
By default, individual insights have their own timerange.
This is a global override for the board which will be passed to all insights on the board. |
| `--time-range-override.end` | `object` | No | This is the end date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to now.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.start` | `object` | No | This is the start date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to the 7 days ago.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.step` | `minute | hour | day | week | month | quarter | year` | No | This is the group by step for aggregation.

If not provided, defaults to group by day. |
| `--time-range-override.timezone` | `string` | No | This is the timezone you want to set for the query.

If not provided, defaults to UTC. |

#### `vapi board delete`

Delete Board

`DELETE /reporting/board/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi board ensure-metrics-overview`

Get Default Metrics Overview Board

`GET /reporting/board/default/metrics-overview`

#### `vapi board get`

Get Board

`GET /reporting/board/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi board list`

Get Boards

`GET /reporting/board`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi board update`

Update Board

`PATCH /reporting/board/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--items` | `string[]` | No | This is the contents of the Board, which is an array of objects defining the type, contents, and position of the widgets on the Board. |
| `--layout` | `object` | No | This is the layout of the Board. |
| `--layout.columns` | `number` | No | This is the number of columns in the Board.
For now, it is fixed to 6. |
| `--name` | `string` | No | This is the name of the Board. |
| `--time-range-override` | `object` | No | This is the timerange override for the board.
By default, individual insights have their own timerange.
This is a global override for the board which will be passed to all insights on the board. |
| `--time-range-override.end` | `object` | No | This is the end date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to now.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.start` | `object` | No | This is the start date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to the 7 days ago.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.step` | `minute | hour | day | week | month | quarter | year` | No | This is the group by step for aggregation.

If not provided, defaults to group by day. |
| `--time-range-override.timezone` | `string` | No | This is the timezone you want to set for the query.

If not provided, defaults to UTC. |

---

### `vapi calls`

#### `vapi calls create`

Creates a call using an assistant or squad. The request can reference saved resources or include transient configurations.

`POST /call`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | No | This is the assistant that will be used for the call. To use an existing assistant, use `assistantId` instead.

To start a call with:
- Assistant, use `assistant`
- Squad, use `squad`
- Workflow, use `workflow` |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--assistant-id` | `string` | No | This is the assistant ID that will be used for the call. To use a transient assistant, use `assistant` instead.

To start a call with:
- Assistant, use `assistantId` or `assistant`
- Squad, use `squadId` or `squad`
- Workflow, use `workflowId` or `workflow` |
| `--assistant-overrides` | `object` | No | These are the overrides for the `assistant` or `assistantId`'s settings and template variables. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--assistant-version` | `string` | No | This is the assistant version to use for this call. Supported only with
direct `assistantId`. Omit to follow the latest version. |
| `--customer` | `object` | No | This is the customer that will be called. To call an existing customer, use `customerId` instead.

Only relevant for `outboundPhoneCall` and `inboundPhoneCall` type. |
| `--customer.assistant-overrides` | `object` | No | These are the overrides for the assistant's settings and template variables specific to this customer.
This allows customization of the assistant's behavior for individual customers in batch calls. |
| `--customer.assistant-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--customer.assistant-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--customer.assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--customer.assistant-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--customer.assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--customer.assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--customer.assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--customer.assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--customer.assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--customer.assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--customer.assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--customer.assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--customer.assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--customer.assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--customer.assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--customer.assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--customer.assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--customer.assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--customer.assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--customer.assistant-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--customer.assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--customer.assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--customer.assistant-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--customer.assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--customer.assistant-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--customer.assistant-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--customer.assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--customer.assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--customer.assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--customer.assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--customer.assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--customer.assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--customer.assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customer.email` | `string` | No | This is the email of the customer. |
| `--customer.extension` | `string` | No | This is the extension that will be dialed after the call is answered. |
| `--customer.external-id` | `string` | No | This is the external ID of the customer. |
| `--customer.name` | `string` | No | This is the name of the customer. This is just for your own reference.

For SIP inbound calls, this is extracted from the `From` SIP header with format `"Display Name" <sip:username@domain>`. |
| `--customer.number` | `string` | No | This is the number of the customer. |
| `--customer.number-e164-check-enabled` | `boolean` | No | This is the flag to toggle the E164 check for the `number` field. This is an advanced property which should be used if you know your use case requires it.

Use cases:
- `false`: To allow non-E164 numbers like `+001234567890`, `1234`, or `abc`. This is useful for dialing out to non-E164 numbers on your SIP trunks.
- `true` (default): To allow only E164 numbers like `+14155551234`. This is standard for PSTN calls.

If `false`, the `number` is still required to only contain alphanumeric characters (regex: `/^\+?[a-zA-Z0-9]+$/`).

@default true (E164 check is enabled) |
| `--customer.sip-uri` | `string` | No | This is the SIP URI of the customer. |
| `--customer.squad-overrides` | `object` | No | These are the overrides applied when the call targets a `squadId`. Mirrors
the call-level `squadOverrides` — use this instead of `assistantOverrides`
when the campaign or call is squad-based. |
| `--customer.squad-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--customer.squad-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--customer.squad-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--customer.squad-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--customer.squad-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--customer.squad-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--customer.squad-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--customer.squad-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--customer.squad-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--customer.squad-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--customer.squad-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--customer.squad-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--customer.squad-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--customer.squad-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--customer.squad-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--customer.squad-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--customer.squad-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--customer.squad-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--customer.squad-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--customer.squad-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--customer.squad-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--customer.squad-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--customer.squad-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--customer.squad-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--customer.squad-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--customer.squad-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--customer.squad-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--customer.squad-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--customer.squad-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--customer.squad-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--customer.squad-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--customer.squad-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--customer.squad-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customer-id` | `string` | No | This is the customer that will be called. To call a transient customer , use `customer` instead.

Only relevant for `outboundPhoneCall` and `inboundPhoneCall` type. |
| `--customers` | `object[]` | No | This is used to issue batch calls to multiple customers.

Only relevant for `outboundPhoneCall`. To call a single customer, use `customer` instead. |
| `--name` | `string` | No | This is the name of the call. This is just for your own reference. |
| `--phone-number` | `object` | No | This is the phone number that will be used for the call. To use an existing number, use `phoneNumberId` instead.

Only relevant for `outboundPhoneCall` and `inboundPhoneCall` type. |
| `--phone-number.assistant-id` | `string` | No | This is the assistant that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId` nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number.fallback-destination` | `string` | No | This is the fallback destination an inbound call will be transferred to if:
1. `assistantId` is not set
2. `squadId` is not set
3. and, `assistant-request` message to the `serverUrl` fails

If this is not set and above conditions are met, the inbound call is hung up with an error message. |
| `--phone-number.hooks` | `string[]` | No | This is the hooks that will be used for incoming calls to this phone number. |
| `--phone-number.name` | `string` | No | This is the name of the phone number. This is just for your own reference. |
| `--phone-number.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server
2. phoneNumber.server
3. org.server |
| `--phone-number.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--phone-number.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--phone-number.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--phone-number.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--phone-number.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--phone-number.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--phone-number.server.url` | `string` | No | This is where the request will be sent. |
| `--phone-number.sms-enabled` | `boolean` | No | Controls whether Vapi sets the messaging webhook URL on the Twilio number during import.

If set to `false`, Vapi will not update the Twilio messaging URL, leaving it as is.
If `true` or omitted (default), Vapi will configure both the voice and messaging URLs.

@default true |
| `--phone-number.squad-id` | `string` | No | This is the squad that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId`, nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number.twilio-account-sid` | `string` | No | This is your Twilio Account SID that will be used to handle this phone number. |
| `--phone-number.twilio-api-key` | `string` | No | This is the Twilio API Key that will be used to handle this phone number. If AuthToken is provided, this will be ignored. |
| `--phone-number.twilio-api-secret` | `string` | No | This is the Twilio API Secret that will be used to handle this phone number. If AuthToken is provided, this will be ignored. |
| `--phone-number.twilio-auth-token` | `string` | No | This is the Twilio Auth Token that will be used to handle this phone number. |
| `--phone-number.twilio-phone-number` | `string` | No | These are the digits of the phone number you own on your Twilio. |
| `--phone-number.workflow-id` | `string` | No | This is the workflow that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId`, nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number-id` | `string` | No | This is the phone number that will be used for the call. To use a transient number, use `phoneNumber` instead.

Only relevant for `outboundPhoneCall` and `inboundPhoneCall` type. |
| `--schedule-plan` | `object` | No | This is the schedule plan of the call. |
| `--schedule-plan.earliest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the earliest time the call can be scheduled. |
| `--schedule-plan.latest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the latest time the call can be scheduled. |
| `--squad` | `object` | No | This is a squad that will be used for the call. To use an existing squad, use `squadId` instead.

To start a call with:
- Assistant, use `assistant` or `assistantId`
- Squad, use `squad` or `squadId`
- Workflow, use `workflow` or `workflowId` |
| `--squad.members` | `object[]` | No | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--squad.members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--squad.members-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad.members-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad.members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad.members-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad.members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad.members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad.members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad.members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad.members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad.members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad.members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad.members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad.members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad.members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad.members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad.members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad.members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad.members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad.members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad.members-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad.members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad.members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad.members-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad.members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad.members-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad.members-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad.members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad.members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad.members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad.members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad.members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad.members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad.members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--squad.name` | `string` | No | This is the name of the squad. |
| `--squad-id` | `string` | No | This is the squad that will be used for the call. To use a transient squad, use `squad` instead.

To start a call with:
- Assistant, use `assistant` or `assistantId`
- Squad, use `squad` or `squadId`
- Workflow, use `workflow` or `workflowId` |
| `--squad-overrides` | `object` | No | These are the overrides for the `squad` or `squadId`'s member settings and template variables.
This will apply to all members of the squad. |
| `--squad-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--squad-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--squad-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--squad-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--squad-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--squad-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--squad-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--squad-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--squad-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--squad-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--squad-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--squad-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--squad-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--squad-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--squad-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--squad-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--squad-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--squad-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--squad-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--squad-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--squad-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--squad-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--squad-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--squad-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--squad-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--squad-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--squad-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--squad-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--squad-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--squad-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--squad-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--squad-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--squad-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--squad-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--squad-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--squad-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--squad-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--squad-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--squad-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--squad-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--squad-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--squad-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--squad-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--squad-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--squad-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--squad-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--squad-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--squad-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--squad-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--squad-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--squad-version` | `string` | No | This is the squad version to use for this call. Supported only with
direct `squadId`. Omit to follow the latest version. |
| `--transport` | `string` | No | This is the transport of the call. |
| `--workflow` | `object` | No | This is a workflow that will be used for the call. To use an existing workflow, use `workflowId` instead.

To start a call with:
- Assistant, use `assistant` or `assistantId`
- Squad, use `squad` or `squadId`
- Workflow, use `workflow` or `workflowId` |
| `--workflow.analysis-plan` | `object` | No | This is the plan for analysis of workflow's calls. Stored in `call.analysis`. |
| `--workflow.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--workflow.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--workflow.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--workflow.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--workflow.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--workflow.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--workflow.artifact-plan` | `object` | No | This is the plan for artifacts generated during workflow's calls. Stored in `call.artifact`. |
| `--workflow.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--workflow.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--workflow.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--workflow.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--workflow.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--workflow.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--workflow.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--workflow.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--workflow.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--workflow.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--workflow.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--workflow.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--workflow.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--workflow.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--workflow.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--workflow.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--workflow.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--workflow.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--workflow.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--workflow.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Both can be used together. Order of precedence:
- Smart denoising
- Fourier denoising |
| `--workflow.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--workflow.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--workflow.compliance-plan` | `object` | No | This is the compliance plan for the workflow. It allows you to configure HIPAA and other compliance settings. |
| `--workflow.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--workflow.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--workflow.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--workflow.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--workflow.credential-ids` | `string[]` | No | These are the credentials that will be used for the workflow calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--workflow.credentials` | `string[]` | No | These are dynamic credentials that will be used for the workflow calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--workflow.edges` | `object[]` | No | Directed connections that determine transitions between nodes. |
| `--workflow.global-prompt` | `string` | No | Prompt applied across the workflow's conversation nodes. |
| `--workflow.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--workflow.keypad-input-plan` | `object` | No | This is the plan for keypad input handling during workflow calls. |
| `--workflow.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--workflow.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--workflow.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--workflow.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--workflow.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--workflow.max-duration-seconds` | `number` | No | This is the maximum duration of the call in seconds.

After this duration, the call will automatically end.

Default is 1800 (30 minutes), max is 43200 (12 hours), and min is 10 seconds. |
| `--workflow.model` | `string` | No | This is the model for the workflow.

This can be overridden at node level using `nodes[n].model`. |
| `--workflow.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the workflow's calls.

Usage:
- To enable live listening of the workflow's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the workflow's calls, set `monitorPlan.controlEnabled` to `true`. |
| `--workflow.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--workflow.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--workflow.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--workflow.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--workflow.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--workflow.name` | `string` | No | Name used to identify the workflow. |
| `--workflow.nodes` | `string[]` | No | Nodes that make up the workflow graph. Conversation nodes interact with the customer, while tool nodes invoke configured tools. |
| `--workflow.observability-plan` | `object` | No | This is the plan for observability of workflow's calls.

Currently, only Langfuse is supported. |
| `--workflow.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--workflow.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--workflow.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--workflow.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--workflow.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--workflow.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--workflow.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. tool.server
2. workflow.server / assistant.server
3. phoneNumber.server
4. org.server |
| `--workflow.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--workflow.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--workflow.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--workflow.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--workflow.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--workflow.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--workflow.server.url` | `string` | No | This is where the request will be sent. |
| `--workflow.start-speaking-plan` | `object` | No | This is the plan for when the workflow nodes should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--workflow.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--workflow.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--workflow.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--workflow.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--workflow.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--workflow.stop-speaking-plan` | `object` | No | This is the plan for when workflow nodes should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--workflow.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--workflow.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--workflow.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--workflow.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--workflow.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--workflow.transcriber` | `string` | No | This is the transcriber for the workflow.

This can be overridden at node level using `nodes[n].transcriber`. |
| `--workflow.voice` | `string` | No | This is the voice for the workflow.

This can be overridden at node level using `nodes[n].voice`. |
| `--workflow.voicemail-detection` | `string` | No | This is the voicemail detection plan for the workflow. |
| `--workflow.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--workflow-id` | `string` | No | This is the workflow that will be used for the call. To use a transient workflow, use `workflow` instead.

To start a call with:
- Assistant, use `assistant` or `assistantId`
- Squad, use `squad` or `squadId`
- Workflow, use `workflow` or `workflowId` |
| `--workflow-overrides` | `object` | No | These are the overrides for the `workflow` or `workflowId`'s settings and template variables. |
| `--workflow-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the workflow messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |

#### `vapi calls delete`

Delete Call

`DELETE /call/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the call. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--ids` | `string[]` | No | These are the Call IDs to be bulk deleted.
If provided, the call ID if any in the request query will be ignored
When requesting a bulk delete, updates when a call is deleted will be sent as a webhook to the server URL configured in the Org settings.
It may take up to a few hours to complete the bulk delete, and will be asynchronous. |

#### `vapi calls download-assistant-recording`

Download Call Assistant Recording

`GET /call/{id}/assistant-recording`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-call-logs`

Download Call Logs

`GET /call/{id}/call-logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-customer-recording`

Download Call Customer Recording

`GET /call/{id}/customer-recording`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-mono-recording`

Download Call Mono Recording

`GET /call/{id}/mono-recording`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-pcap`

Download Call Packet Capture (pcap)

`GET /call/{id}/pcap`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-stereo-recording`

Download Call Stereo Recording

`GET /call/{id}/stereo-recording`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls download-video-recording`

Download Call Video Recording

`GET /call/{id}/video-recording`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | Call ID |

#### `vapi calls get`

Returns the call identified by its ID, including its status, configuration, and available call data.

`GET /call/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the call. |

#### `vapi calls list`

Returns calls for the authenticated organization. Filter results by call ID, assistant ID, phone number ID, or creation and update timestamps.

`GET /call`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | This is the unique identifier for the call. |
| `--assistant-id` | `string` | No | This will return calls with the specified assistantId. |
| `--phone-number-id` | `string` | No | This is the phone number that will be used for the call. To use a transient number, use `phoneNumber` instead.

Only relevant for `outboundPhoneCall` and `inboundPhoneCall` type. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi calls update`

Update Call

`PATCH /call/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the call. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | This is the name of the call. This is just for your own reference. |

---

### `vapi campaigns`

#### `vapi campaigns create`

Creates an outbound calling campaign that calls a set of customers.

`POST /campaign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string` | No | This is the assistant ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |
| `--assistant-overrides` | `object` | No | These are the overrides for the assistant's settings and template variables for the campaign. Use this when the campaign targets an `assistantId`. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customers` | `object[]` | No | These are the customers that will be called in the campaign. Required if dialPlan is not provided. Maximum of 10000 customers per campaign. |
| `--dial-plan` | `object[]` | No | This is a list of dial entries, each specifying a phone number and the customers to call using that number. Use this when you want different phone numbers to call different sets of customers. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--duplicate-from-campaign-id` | `string` | No | Optional campaign ID to duplicate config from. Provided fields in the request override the source. If `customers` is omitted, contacts are copied from the source. |
| `--max-concurrency` | `number` | No | This is the maximum number of concurrent calls that will be made for the campaign. Defaults to 10. Maximum of 500, and may not exceed your subscription's concurrency limit. |
| `--name` | `string` | Yes | This is the name of the campaign. This is just for your own reference. |
| `--phone-number-id` | `string` | No | This is the phone number ID that will be used for the campaign calls. Required if dialPlan is not provided. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--predial-plan` | `object` | No | This opts the campaign into the blocking `campaign.predial` eligibility webhook. When set, every contact triggers a `campaign.predial` POST to the Server URL before dialing, and the response `{ eligible: boolean }` decides whether the call is placed. Requires `server`. When unset, no pre-dial webhook is sent. |
| `--predial-plan.enabled` | `boolean` | No | Whether the pre-dial eligibility webhook is active. Defaults to true when `predialPlan` is set. Set to false to keep the plan without running the webhook (useful when duplicating a campaign). |
| `--schedule-plan` | `object` | No | This is the schedule plan for the campaign. Calls will start at startedAt and continue until your subscription's concurrency limit is reached. Any remaining calls will be retried for up to one hour as capacity becomes available. After that hour or after latestAt, whichever comes first, any calls that couldn't be placed won't be retried. |
| `--schedule-plan.earliest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the earliest time the call can be scheduled. |
| `--schedule-plan.latest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the latest time the call can be scheduled. |
| `--server` | `object` | No | This is the server (URL, auth headers, timeout, etc.) for the campaign webhooks. |
| `--server.backoff-plan` | `object` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--server.backoff-plan.base-delay-seconds` | `number` | No | Base delay in seconds. For fixed backoff, this is the delay between retries. For exponential backoff, this is the initial delay. |
| `--server.backoff-plan.excluded-status-codes` | `object[]` | No | HTTP status codes that should not trigger a retry. By default, any non-2xx status code not listed here can be retried. |
| `--server.backoff-plan.max-retries` | `integer` | No | Total number of attempts, including the first request. For example, `3` sends the request up to 3 times. Values of `0` and `1` both send it once, with no retries. Defaults to 0. |
| `--server.backoff-plan.type` | `fixed | exponential | ` | No | This is the type of backoff plan to use. Defaults to fixed.

@default fixed |
| `--server.credential-id` | `string` | No | The credential ID for server authentication |
| `--server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--server.url` | `string` | No | This is where the request will be sent. |
| `--server-messages` | `campaign.started | campaign.cancelled | campaign.ended | campaign.archived | campaign.unarchived | contact.dispatched | contact.completed | contact.failed | contact.skipped | contact.predial-failed | campaign.job.continued[]` | No | These are the messages that will be sent to your Server URL. |
| `--squad-id` | `string` | No | This is the squad ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |
| `--squad-overrides` | `object` | No | These are the overrides for the squad and template variables for the campaign. Use this when the campaign targets a `squadId`. Per-contact `squadOverrides` are deep-merged on top of this at dispatch time. |
| `--squad-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--squad-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--squad-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--squad-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--squad-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--squad-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--squad-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--squad-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--squad-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--squad-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--squad-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--squad-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--squad-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--squad-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--squad-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--squad-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--squad-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--squad-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--squad-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--squad-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--squad-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--squad-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--squad-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--squad-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--squad-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--squad-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--squad-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--squad-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--squad-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--squad-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--squad-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--squad-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--squad-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--squad-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--squad-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--squad-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--squad-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--squad-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--squad-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--squad-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--squad-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--squad-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--squad-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--squad-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--squad-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--squad-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--squad-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--squad-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--squad-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--squad-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--workflow-id` | `string` | No | This is the workflow ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |

#### `vapi campaigns create-v2`

Create Campaign V2

`POST /v2/campaign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string` | No | This is the assistant ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |
| `--assistant-overrides` | `object` | No | These are the overrides for the assistant's settings and template variables for the campaign. Use this when the campaign targets an `assistantId`. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customers` | `object[]` | No | These are the customers that will be called in the campaign. Required if dialPlan is not provided. Maximum of 10000 customers per campaign. |
| `--dial-plan` | `object[]` | No | This is a list of dial entries, each specifying a phone number and the customers to call using that number. Use this when you want different phone numbers to call different sets of customers. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--duplicate-from-campaign-id` | `string` | No | Optional campaign ID to duplicate config from. Provided fields in the request override the source. If `customers` is omitted, contacts are copied from the source. |
| `--max-concurrency` | `number` | No | This is the maximum number of concurrent calls that will be made for the campaign. Defaults to 10. Maximum of 500, and may not exceed your subscription's concurrency limit. |
| `--name` | `string` | Yes | This is the name of the campaign. This is just for your own reference. |
| `--phone-number-id` | `string` | No | This is the phone number ID that will be used for the campaign calls. Required if dialPlan is not provided. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--predial-plan` | `object` | No | This opts the campaign into the blocking `campaign.predial` eligibility webhook. When set, every contact triggers a `campaign.predial` POST to the Server URL before dialing, and the response `{ eligible: boolean }` decides whether the call is placed. Requires `server`. When unset, no pre-dial webhook is sent. |
| `--predial-plan.enabled` | `boolean` | No | Whether the pre-dial eligibility webhook is active. Defaults to true when `predialPlan` is set. Set to false to keep the plan without running the webhook (useful when duplicating a campaign). |
| `--schedule-plan` | `object` | No | This is the schedule plan for the campaign. Calls will start at startedAt and continue until your subscription's concurrency limit is reached. Any remaining calls will be retried for up to one hour as capacity becomes available. After that hour or after latestAt, whichever comes first, any calls that couldn't be placed won't be retried. |
| `--schedule-plan.earliest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the earliest time the call can be scheduled. |
| `--schedule-plan.latest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the latest time the call can be scheduled. |
| `--server` | `object` | No | This is the server (URL, auth headers, timeout, etc.) for the campaign webhooks. |
| `--server.backoff-plan` | `object` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--server.backoff-plan.base-delay-seconds` | `number` | No | Base delay in seconds. For fixed backoff, this is the delay between retries. For exponential backoff, this is the initial delay. |
| `--server.backoff-plan.excluded-status-codes` | `object[]` | No | HTTP status codes that should not trigger a retry. By default, any non-2xx status code not listed here can be retried. |
| `--server.backoff-plan.max-retries` | `integer` | No | Total number of attempts, including the first request. For example, `3` sends the request up to 3 times. Values of `0` and `1` both send it once, with no retries. Defaults to 0. |
| `--server.backoff-plan.type` | `fixed | exponential | ` | No | This is the type of backoff plan to use. Defaults to fixed.

@default fixed |
| `--server.credential-id` | `string` | No | The credential ID for server authentication |
| `--server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--server.url` | `string` | No | This is where the request will be sent. |
| `--server-messages` | `campaign.started | campaign.cancelled | campaign.ended | campaign.archived | campaign.unarchived | contact.dispatched | contact.completed | contact.failed | contact.skipped | contact.predial-failed | campaign.job.continued[]` | No | These are the messages that will be sent to your Server URL. |
| `--squad-id` | `string` | No | This is the squad ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |
| `--squad-overrides` | `object` | No | These are the overrides for the squad and template variables for the campaign. Use this when the campaign targets a `squadId`. Per-contact `squadOverrides` are deep-merged on top of this at dispatch time. |
| `--squad-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--squad-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--squad-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--squad-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--squad-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--squad-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--squad-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--squad-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--squad-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--squad-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--squad-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--squad-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--squad-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--squad-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--squad-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--squad-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--squad-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--squad-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--squad-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--squad-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--squad-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--squad-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--squad-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--squad-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--squad-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--squad-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--squad-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--squad-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--squad-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--squad-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--squad-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--squad-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--squad-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--squad-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--squad-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--squad-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--squad-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--squad-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--squad-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--squad-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--squad-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--squad-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--squad-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--squad-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--squad-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--squad-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--squad-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--squad-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--squad-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--squad-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--squad-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--squad-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--squad-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--squad-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--squad-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--squad-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--workflow-id` | `string` | No | This is the workflow ID that will be used for the campaign calls. Note: Only one of assistantId, workflowId, or squadId can be used. |

#### `vapi campaigns delete`

Deletes the outbound calling campaign identified by its ID.

`DELETE /campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the campaign. |

#### `vapi campaigns delete-v2`

Delete Campaign

`DELETE /v2/campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi campaigns get`

Returns the outbound calling campaign identified by its ID.

`GET /campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the campaign. |

#### `vapi campaigns get-v2`

Get Campaign V2

`GET /v2/campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |
| `--include-counters` | `boolean` | No | When true, the response includes `contactCounters` and `callMetrics`.
These are aggregate queries over the campaign's contacts and events, so
they are opt-in rather than paid for on every read. Defaults to false. |

#### `vapi campaigns list`

Returns outbound calling campaigns for the authenticated organization. Filter results by campaign ID, status, or creation and update timestamps.

`GET /campaign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | Filters campaigns by ID. |
| `--status` | `scheduled | in-progress | ended | cancelled | archived` | No | Filters campaigns by status. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi campaigns list-contacts-v2`

Get Campaign V2 Contacts

`GET /v2/campaign/{id}/contacts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |
| `--status` | `contact.pending | contact.dispatched | contact.completed | contact.failed | contact.skipped | contact.predial-failed[]` | No | This is the status to filter contacts by. Pass once or multiple times to
filter on any of the provided statuses. |
| `--limit` | `number` | No | This is the maximum number of contacts to return. Defaults to 50. |
| `--sort-by` | `position | status` | No | This is the column to sort by. Defaults to `position` — the order contacts
were uploaded, which is also dial order.

`status` sorts by the enum's declaration order rather than alphabetically,
which means it reads as a lifecycle: pending, dispatched, completed,
failed, skipped, predial-failed.

Only columns on `campaign_contact` are sortable. Call-level values such as
cost or duration live on the call and are attached after this query, so
sorting by them here would only reorder the current page. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |

#### `vapi campaigns list-v2`

List Campaigns V2

`GET /v2/campaign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No |  |
| `--status` | `scheduled | in-progress | ended | cancelled | archived` | No |  |
| `--include-counters` | `boolean` | No | When true, every campaign in the response includes `contactCounters` and
`callMetrics`. These are aggregate queries over contacts and events —
batched across the page, so the cost is three queries per request rather
than three per campaign, but still opt-in rather than paid for on every
read. Defaults to false. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi campaigns update`

Updates the outbound calling campaign identified by its ID. Campaigns can be ended by updating their status to `ended`.

`PATCH /campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string` | No | This is the assistant ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |
| `--dial-plan` | `object[]` | No | This is a list of dial entries, each specifying a phone number and the customers to call using that number. Can only be updated if campaign is not in progress or has ended. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--name` | `string` | No | This is the name of the campaign. This is just for your own reference. |
| `--phone-number-id` | `string` | No | This is the phone number ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended.
Note: `phoneNumberId` and `dialPlan` are mutually exclusive. |
| `--schedule-plan` | `object` | No | This is the schedule plan for the campaign.
Can only be updated if campaign is not in progress or has ended. |
| `--schedule-plan.earliest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the earliest time the call can be scheduled. |
| `--schedule-plan.latest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the latest time the call can be scheduled. |
| `--squad-id` | `string` | No | This is the squad ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |
| `--status` | `ended | cancelled` | No | Set to 'cancelled' to stop the campaign ('ended' is a V1 alias). Scheduled
calls are deleted; in-progress calls are allowed to finish. |
| `--workflow-id` | `string` | No | This is the workflow ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |

#### `vapi campaigns update-v2`

Update Campaign

`PATCH /v2/campaign/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string` | No | This is the assistant ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |
| `--dial-plan` | `object[]` | No | This is a list of dial entries, each specifying a phone number and the customers to call using that number. Can only be updated if campaign is not in progress or has ended. Note: phoneNumberId and dialPlan are mutually exclusive. |
| `--name` | `string` | No | This is the name of the campaign. This is just for your own reference. |
| `--phone-number-id` | `string` | No | This is the phone number ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended.
Note: `phoneNumberId` and `dialPlan` are mutually exclusive. |
| `--schedule-plan` | `object` | No | This is the schedule plan for the campaign.
Can only be updated if campaign is not in progress or has ended. |
| `--schedule-plan.earliest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the earliest time the call can be scheduled. |
| `--schedule-plan.latest-at` | `string (date-time)` | No | This is the ISO 8601 date-time string of the latest time the call can be scheduled. |
| `--squad-id` | `string` | No | This is the squad ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |
| `--status` | `ended | cancelled` | No | Set to 'cancelled' to stop the campaign ('ended' is a V1 alias). Scheduled
calls are deleted; in-progress calls are allowed to finish. |
| `--workflow-id` | `string` | No | This is the workflow ID that will be used for the campaign calls.
Can only be updated if campaign is not in progress or has ended. |

---

### `vapi chats`

#### `vapi chats create` `[BETA]`

Creates a new chat with optional SMS delivery via transport field. Requires at least one of: assistantId/assistant, sessionId, or previousChatId. Note: sessionId and previousChatId are mutually exclusive. Transport field enables SMS delivery with two modes: (1) New conversation - provide transport.phoneNumberId and transport.customer to create a new session, (2) Existing conversation - provide sessionId to use existing session data. Cannot specify both sessionId and transport fields together. The transport.useLLMGeneratedMessageForOutbound flag controls whether input is processed by LLM (true, default) or forwarded directly as SMS (false).

`POST /chat`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | No | This is the assistant that will be used for the chat. To use an existing assistant, use `assistantId` instead. |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--assistant-id` | `string` | No | This is the assistant that will be used for the chat. To use an existing assistant, use `assistantId` instead. |
| `--assistant-overrides` | `object` | No | These are the variable values that will be used to replace template variables in the assistant messages.
Only variable substitution is supported in chat contexts - other assistant properties cannot be overridden. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--input` | `string` | Yes | This is the input text for the chat.
Can be a string or an array of chat messages.
This field is REQUIRED for chat creation. |
| `--name` | `string` | No | This is the name of the chat. This is just for your own reference. |
| `--previous-chat-id` | `string` | No | This is the ID of the chat that will be used as context for the new chat.
The messages from the previous chat will be used as context.
Mutually exclusive with sessionId. |
| `--session-id` | `string` | No | This is the ID of the session that will be used for the chat.
Mutually exclusive with previousChatId. |
| `--squad` | `object` | No | This is the squad that will be used for the chat. To use an existing squad, use `squadId` instead. |
| `--squad.members` | `object[]` | No | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--squad.members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--squad.members-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad.members-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad.members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad.members-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad.members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad.members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad.members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad.members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad.members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad.members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad.members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad.members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad.members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad.members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad.members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad.members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad.members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad.members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad.members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad.members-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad.members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad.members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad.members-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad.members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad.members-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad.members-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad.members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad.members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad.members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad.members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad.members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad.members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad.members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--squad.name` | `string` | No | This is the name of the squad. |
| `--squad-id` | `string` | No | This is the squad that will be used for the chat. To use a transient squad, use `squad` instead. |
| `--stream` | `boolean` | No | This is a flag that determines whether the response should be streamed.
When true, the response will be sent as chunks of text. |
| `--transport` | `object` | No | This is used to send the chat through a transport like SMS.
If transport.phoneNumberId and transport.customer are provided, creates a new session.
If sessionId is provided without transport fields, uses existing session data.
Cannot specify both sessionId and transport fields (phoneNumberId/customer) together. |
| `--transport.conversation-type` | `chat` | No | This is the conversation type of the call (ie, voice or chat). |
| `--transport.customer` | `object` | No | This is the customer who will receive the SMS.
If provided, will create a new session. If not provided, uses existing session's customer. |
| `--transport.customer.assistant-overrides` | `string` | No | These are the overrides for the assistant's settings and template variables specific to this customer.
This allows customization of the assistant's behavior for individual customers in batch calls. |
| `--transport.customer.email` | `string` | No | This is the email of the customer. |
| `--transport.customer.extension` | `string` | No | This is the extension that will be dialed after the call is answered. |
| `--transport.customer.external-id` | `string` | No | This is the external ID of the customer. |
| `--transport.customer.name` | `string` | No | This is the name of the customer. This is just for your own reference.

For SIP inbound calls, this is extracted from the `From` SIP header with format `"Display Name" <sip:username@domain>`. |
| `--transport.customer.number` | `string` | No | This is the number of the customer. |
| `--transport.customer.number-e164-check-enabled` | `boolean` | No | This is the flag to toggle the E164 check for the `number` field. This is an advanced property which should be used if you know your use case requires it.

Use cases:
- `false`: To allow non-E164 numbers like `+001234567890`, `1234`, or `abc`. This is useful for dialing out to non-E164 numbers on your SIP trunks.
- `true` (default): To allow only E164 numbers like `+14155551234`. This is standard for PSTN calls.

If `false`, the `number` is still required to only contain alphanumeric characters (regex: `/^\+?[a-zA-Z0-9]+$/`).

@default true (E164 check is enabled) |
| `--transport.customer.sip-uri` | `string` | No | This is the SIP URI of the customer. |
| `--transport.customer.squad-overrides` | `string` | No | These are the overrides applied when the call targets a `squadId`. Mirrors
the call-level `squadOverrides` — use this instead of `assistantOverrides`
when the campaign or call is squad-based. |
| `--transport.customer-id` | `string` | No | This is the customerId of the customer who will receive the SMS. |
| `--transport.phone-number-id` | `string` | No | This is the phone number that will be used to send the SMS.
If provided, will create a new session. If not provided, uses existing session's phoneNumberId.
The phone number must have SMS enabled and belong to your organization. |
| `--transport.type` | `twilio.sms` | No | The type of transport to use for sending the chat response.
Currently supports 'twilio.sms' for SMS delivery via Twilio. |
| `--transport.use-l-l-m-generated-message-for-outbound` | `boolean` | No | Whether to use LLM-generated messages for outbound SMS.
When true (default), input is processed by the assistant for a response.
When false, the input text is forwarded directly as the SMS message without LLM processing.
Useful for sending pre-defined messages or notifications. |

#### `vapi chats createResponse` `[BETA]`

Create Chat (OpenAI Compatible)

`POST /chat/responses`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | No | This is the assistant that will be used for the chat. To use an existing assistant, use `assistantId` instead. |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--assistant-id` | `string` | No | This is the assistant that will be used for the chat. To use an existing assistant, use `assistantId` instead. |
| `--assistant-overrides` | `object` | No | These are the variable values that will be used to replace template variables in the assistant messages.
Only variable substitution is supported in chat contexts - other assistant properties cannot be overridden. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--input` | `string` | Yes | This is the input text for the chat.
Can be a string or an array of chat messages.
This field is REQUIRED for chat creation. |
| `--name` | `string` | No | This is the name of the chat. This is just for your own reference. |
| `--previous-chat-id` | `string` | No | This is the ID of the chat that will be used as context for the new chat.
The messages from the previous chat will be used as context.
Mutually exclusive with sessionId. |
| `--session-id` | `string` | No | This is the ID of the session that will be used for the chat.
Mutually exclusive with previousChatId. |
| `--squad` | `object` | No | This is the squad that will be used for the chat. To use an existing squad, use `squadId` instead. |
| `--squad.members` | `object[]` | No | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--squad.members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--squad.members-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad.members-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad.members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad.members-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad.members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad.members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad.members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad.members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad.members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad.members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad.members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad.members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad.members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad.members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad.members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad.members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad.members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad.members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad.members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad.members-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad.members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad.members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad.members-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad.members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad.members-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad.members-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad.members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad.members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad.members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad.members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad.members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad.members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad.members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--squad.name` | `string` | No | This is the name of the squad. |
| `--squad-id` | `string` | No | This is the squad that will be used for the chat. To use a transient squad, use `squad` instead. |
| `--stream` | `boolean` | No | Whether to stream the response or not. |
| `--transport` | `object` | No | This is used to send the chat through a transport like SMS.
If transport.phoneNumberId and transport.customer are provided, creates a new session.
If sessionId is provided without transport fields, uses existing session data.
Cannot specify both sessionId and transport fields (phoneNumberId/customer) together. |
| `--transport.conversation-type` | `chat` | No | This is the conversation type of the call (ie, voice or chat). |
| `--transport.customer` | `object` | No | This is the customer who will receive the SMS.
If provided, will create a new session. If not provided, uses existing session's customer. |
| `--transport.customer.assistant-overrides` | `string` | No | These are the overrides for the assistant's settings and template variables specific to this customer.
This allows customization of the assistant's behavior for individual customers in batch calls. |
| `--transport.customer.email` | `string` | No | This is the email of the customer. |
| `--transport.customer.extension` | `string` | No | This is the extension that will be dialed after the call is answered. |
| `--transport.customer.external-id` | `string` | No | This is the external ID of the customer. |
| `--transport.customer.name` | `string` | No | This is the name of the customer. This is just for your own reference.

For SIP inbound calls, this is extracted from the `From` SIP header with format `"Display Name" <sip:username@domain>`. |
| `--transport.customer.number` | `string` | No | This is the number of the customer. |
| `--transport.customer.number-e164-check-enabled` | `boolean` | No | This is the flag to toggle the E164 check for the `number` field. This is an advanced property which should be used if you know your use case requires it.

Use cases:
- `false`: To allow non-E164 numbers like `+001234567890`, `1234`, or `abc`. This is useful for dialing out to non-E164 numbers on your SIP trunks.
- `true` (default): To allow only E164 numbers like `+14155551234`. This is standard for PSTN calls.

If `false`, the `number` is still required to only contain alphanumeric characters (regex: `/^\+?[a-zA-Z0-9]+$/`).

@default true (E164 check is enabled) |
| `--transport.customer.sip-uri` | `string` | No | This is the SIP URI of the customer. |
| `--transport.customer.squad-overrides` | `string` | No | These are the overrides applied when the call targets a `squadId`. Mirrors
the call-level `squadOverrides` — use this instead of `assistantOverrides`
when the campaign or call is squad-based. |
| `--transport.customer-id` | `string` | No | This is the customerId of the customer who will receive the SMS. |
| `--transport.phone-number-id` | `string` | No | This is the phone number that will be used to send the SMS.
If provided, will create a new session. If not provided, uses existing session's phoneNumberId.
The phone number must have SMS enabled and belong to your organization. |
| `--transport.type` | `twilio.sms` | No | The type of transport to use for sending the chat response.
Currently supports 'twilio.sms' for SMS delivery via Twilio. |
| `--transport.use-l-l-m-generated-message-for-outbound` | `boolean` | No | Whether to use LLM-generated messages for outbound SMS.
When true (default), input is processed by the assistant for a response.
When false, the input text is forwarded directly as the SMS message without LLM processing.
Useful for sending pre-defined messages or notifications. |

#### `vapi chats delete` `[BETA]`

Delete Chat

`DELETE /chat/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes |  |

#### `vapi chats get` `[BETA]`

Get Chat

`GET /chat/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes |  |

#### `vapi chats list` `[BETA]`

List Chats

`GET /chat`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | This is the unique identifier for the chat to filter by. |
| `--assistant-id` | `string` | No | This is the unique identifier for the assistant that will be used for the chat. |
| `--assistant-id-any` | `string` | No | Filter by multiple assistant IDs. Provide as comma-separated values. |
| `--squad-id` | `string` | No | This is the unique identifier for the squad that will be used for the chat. |
| `--session-id` | `string` | No | This is the unique identifier for the session that will be used for the chat. |
| `--previous-chat-id` | `string` | No | This is the unique identifier for the previous chat to filter by. |
| `--id-any` | `string` | No | Filter by multiple chat IDs. Provide as comma-separated values. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

---

### `vapi eval`

#### `vapi eval create`

Creates a reusable eval that defines a mock conversation and checkpoints for evaluating assistant responses and tool calls.

`POST /eval`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | This is the description of the eval.
This helps describe the eval and its purpose in detail. It will not be used to evaluate the flow of the conversation. |
| `--messages` | `string[]` | Yes | This is the mock conversation that will be used to evaluate the flow of the conversation.

Mock Messages are used to simulate the flow of the conversation

Evaluation Messages are used as checkpoints in the flow where the model's response to previous conversation needs to be evaluated to check the content and tool calls |
| `--name` | `string` | No | This is the name of the eval.
It helps identify what the eval is checking for. |
| `--type` | `chat.mockConversation` | Yes | This is the type of the eval.
Currently it is fixed to `chat.mockConversation`. |

#### `vapi eval delete`

Delete Eval

`DELETE /eval/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the eval definition. |

#### `vapi eval delete-run`

Delete Eval Run

`DELETE /eval/run/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the eval run. |

#### `vapi eval get`

Returns the eval definition identified by its ID.

`GET /eval/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the eval definition. |

#### `vapi eval get-run`

Get Eval Run

`GET /eval/run/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the eval run. |

#### `vapi eval list`

Returns eval definitions for the authenticated organization. Filter results by ID or creation and update timestamps.

`GET /eval`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | Filters eval definitions by ID. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi eval list-runs`

Returns eval runs for the authenticated organization. Filter results by ID or creation and update timestamps.

`GET /eval/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sort-by` | `createdAt` | No |  |
| `--search` | `string` | No | Literal, case-insensitive search across eval and assistant names. |
| `--id` | `string` | No | Filters eval runs by ID. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |

#### `vapi eval run`

Runs a saved or transient eval against an assistant or squad and creates an eval-run record containing the results.

`POST /eval/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--eval` | `object` | No | This is the transient eval that will be run |
| `--eval.description` | `string` | No | This is the description of the eval.
This helps describe the eval and its purpose in detail. It will not be used to evaluate the flow of the conversation. |
| `--eval.messages` | `string[]` | No | This is the mock conversation that will be used to evaluate the flow of the conversation.

Mock Messages are used to simulate the flow of the conversation

Evaluation Messages are used as checkpoints in the flow where the model's response to previous conversation needs to be evaluated to check the content and tool calls |
| `--eval.name` | `string` | No | This is the name of the eval.
It helps identify what the eval is checking for. |
| `--eval.type` | `chat.mockConversation` | No | This is the type of the eval.
Currently it is fixed to `chat.mockConversation`. |
| `--eval-id` | `string` | No | This is the id of the eval that will be run. |
| `--target` | `string` | Yes | This is the target that will be run against the eval |
| `--type` | `eval` | Yes | This is the type of the run.
Currently it is fixed to `eval`. |

#### `vapi eval update`

Update Eval

`PATCH /eval/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the eval definition. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | This is the description of the eval.
This helps describe the eval and its purpose in detail. It will not be used to evaluate the flow of the conversation. |
| `--messages` | `string[]` | No | This is the mock conversation that will be used to evaluate the flow of the conversation.

Mock Messages are used to simulate the flow of the conversation

Evaluation Messages are used as checkpoints in the flow where the model's response to previous conversation needs to be evaluated to check the content and tool calls |
| `--name` | `string` | No | This is the name of the eval.
It helps identify what the eval is checking for. |
| `--type` | `chat.mockConversation` | No | This is the type of the eval.
Currently it is fixed to `chat.mockConversation`. |

---

### `vapi files`

#### `vapi files create`

Upload File

`POST /file`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--file` | `PATH|@PATH|\@LITERAL|-` | Yes | File to upload. The file to upload. |
| `--metadata` | `string` | No | Optional JSON-encoded metadata for multipart uploads. |
| `--purpose` | `assistant | composer-attachment | knowledge-base-v2` | No | Optional product flow that owns the uploaded file. |

#### `vapi files delete`

Delete File

`DELETE /file/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the file. |

#### `vapi files get`

Get File

`GET /file/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the file. |

#### `vapi files list`

Returns files uploaded to the authenticated organization.

`GET /file`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--purpose` | `assistant | composer-attachment | knowledge-base-v2` | No | Only return files with this purpose. When omitted, files of every purpose except composer attachments are returned. |

#### `vapi files update`

Updates the name of the uploaded file identified by its ID.

`PATCH /file/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the file. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | This is the name of the file. This is just for your own reference. |

---

### `vapi insight`

#### `vapi insight create`

Creates a saved reporting insight that queries call data and presents the results as a bar chart, pie chart, line chart, or text value.

`POST /reporting/insight`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `vapi insight delete`

Delete Insight

`DELETE /reporting/insight/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the reporting insight. |

#### `vapi insight get`

Returns the reporting insight identified by its ID.

`GET /reporting/insight/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the reporting insight. |

#### `vapi insight list`

Returns saved reporting insights for the authenticated organization. Filter results by ID or creation and update timestamps.

`GET /reporting/insight`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | Filters reporting insights by ID. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi insight preview`

Runs an insight definition without first saving it, returning a preview of the resulting chart or text value.

`POST /reporting/insight/preview`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `vapi insight run`

Runs a saved reporting insight, optionally overriding its time range and response format.

`POST /reporting/insight/{id}/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the reporting insight. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string` | No | Optional runtime assistant scope for dashboards.
This is applied to call-table queries without mutating the saved insight. |
| `--format-plan` | `object` | No | Output-formatting instructions applied to the insight run. |
| `--format-plan.format` | `raw | recharts` | No | This is the format of the data to return.
If not provided, defaults to "raw".
Raw provides the data as fetched from the database, with formulas evaluated.
Recharts provides the data in a format that can is ready to be used by recharts.js to render charts. |
| `--time-range-override` | `object` | No | This is the optional time range override for the insight.
If provided, overrides every field in the insight's timeRange.
If this is provided with missing fields, defaults will be used, not the insight's timeRange.
start default - "-7d"
end default - "now"
step default - "day"
For Pie and Text Insights, step will be ignored even if provided. |
| `--time-range-override.end` | `object` | No | This is the end date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to now.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.start` | `object` | No | This is the start date for the time range.

Should be a valid ISO 8601 date-time string or relative time string.
If not provided, defaults to the 7 days ago.

Relative time strings of the format "-{number}{unit}" are allowed.

Valid units are:
- d: days
- h: hours
- w: weeks
- m: months
- y: years |
| `--time-range-override.step` | `minute | hour | day | week | month | quarter | year` | No | This is the group by step for aggregation.

If not provided, defaults to group by day. |
| `--time-range-override.timezone` | `string` | No | This is the timezone you want to set for the query.

If not provided, defaults to UTC. |

#### `vapi insight update`

Update Insight

`PATCH /reporting/insight/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the reporting insight. |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

---

### `vapi observability-scorecard`

#### `vapi observability-scorecard create`

Creates a scorecard containing metrics, scoring conditions, and optional links to assistants whose calls should be evaluated.

`POST /observability/scorecard`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-ids` | `string[]` | No | These are the assistant IDs that this scorecard is linked to.
When linked to assistants, this scorecard will be available for evaluation during those assistants' calls. |
| `--description` | `string` | No | This is the description of the scorecard. It is only for user reference and will not be used for any evaluation. |
| `--metrics` | `object[]` | Yes | These are the metrics that will be used to evaluate the scorecard.
Each metric will have a set of conditions and points that will be used to generate the score. |
| `--name` | `string` | No | This is the name of the scorecard. It is only for user reference and will not be used for any evaluation. |

#### `vapi observability-scorecard delete`

Delete Scorecard

`DELETE /observability/scorecard/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the scorecard. |

#### `vapi observability-scorecard get`

Get Scorecard

`GET /observability/scorecard/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the scorecard. |

#### `vapi observability-scorecard list`

Returns scorecards for the authenticated organization. Filter results by ID or creation and update timestamps.

`GET /observability/scorecard`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | Filters scorecards by ID. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi observability-scorecard update`

Update Scorecard

`PATCH /observability/scorecard/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the scorecard. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-ids` | `string[]` | No | These are the assistant IDs that this scorecard is linked to.
When linked to assistants, this scorecard will be available for evaluation during those assistants' calls. |
| `--description` | `string` | No | This is the description of the scorecard. It is only for user reference and will not be used for any evaluation. |
| `--metrics` | `object[]` | No | These are the metrics that will be used to evaluate the scorecard.
Each metric will have a set of conditions and points that will be used to generate the score. |
| `--name` | `string` | No | This is the name of the scorecard. It is only for user reference and will not be used for any evaluation. |

---

### `vapi phone-numbers`

#### `vapi phone-numbers create`

Creates a Vapi phone number or imports a phone number from a supported provider, including Twilio, Vonage, Telnyx, or a bring-your-own provider.

`POST /phone-number`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `vapi phone-numbers delete`

Delete Phone Number

`DELETE /phone-number/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the phone number. |

#### `vapi phone-numbers get`

Get Phone Number

`GET /phone-number/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the phone number. |

#### `vapi phone-numbers list`

Returns phone numbers for the authenticated organization. Filter results by creation or update timestamps and limit the number returned.

`GET /phone-number`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi phone-numbers list-paginated`

Returns a paginated list of phone numbers for the authenticated organization. Search by name, number, or SIP URI using a partial, case-insensitive match, and filter by creation or update timestamps.

`GET /v2/phone-number`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--search` | `string` | No | This will search phone numbers by name, number, or SIP URI (partial match, case-insensitive). |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi phone-numbers update`

Updates the specified fields of the phone number resource identified by its ID.

`PATCH /phone-number/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the phone number. |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

---

### `vapi provider-resources`

#### `vapi provider-resources create`

Creates a pronunciation-dictionary resource for a supported provider, currently Cartesia or ElevenLabs.

`POST /provider/{provider}/{resourceName}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--content-type` | `string` | No |  |
| `--provider` | `cartesia | 11labs` | Yes | The provider (e.g., 11labs) |
| `--resource-name` | `pronunciation-dictionary` | Yes | The resource name (e.g., pronunciation-dictionary) |

#### `vapi provider-resources delete`

Deletes the provider resource identified by its Vapi resource ID.

`DELETE /provider/{provider}/{resourceName}/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--provider` | `cartesia | 11labs` | Yes | The provider (e.g., 11labs) |
| `--resource-name` | `pronunciation-dictionary` | Yes | The resource name (e.g., pronunciation-dictionary) |
| `--id` | `string (uuid)` | Yes | The unique identifier of the provider resource. |

#### `vapi provider-resources get`

Returns the provider resource identified by its Vapi resource ID.

`GET /provider/{provider}/{resourceName}/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--provider` | `cartesia | 11labs` | Yes | The provider (e.g., 11labs) |
| `--resource-name` | `pronunciation-dictionary` | Yes | The resource name (e.g., pronunciation-dictionary) |
| `--id` | `string (uuid)` | Yes | The unique identifier of the provider resource. |

#### `vapi provider-resources list`

Returns a paginated list of provider resources for the authenticated organization. Filter pronunciation dictionaries by provider, resource ID, or creation and update timestamps.

`GET /provider/{provider}/{resourceName}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--provider` | `cartesia | 11labs` | Yes | The provider (e.g., 11labs) |
| `--resource-name` | `pronunciation-dictionary` | Yes | The resource name (e.g., pronunciation-dictionary) |
| `--id` | `string` | No | Filters provider resources by their resource ID. |
| `--resource-id` | `string` | No | Filters provider resources by their provider-specific resource ID. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi provider-resources update`

Updates the provider resource identified by its Vapi resource ID.

`PATCH /provider/{provider}/{resourceName}/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--provider` | `cartesia | 11labs` | Yes | The provider (e.g., 11labs) |
| `--resource-name` | `pronunciation-dictionary` | Yes | The resource name (e.g., pronunciation-dictionary) |
| `--id` | `string (uuid)` | Yes | The unique identifier of the provider resource. |

---

### `vapi sessions`

#### `vapi sessions create` `[BETA]`

Create Session

`POST /session`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | No | This is the assistant configuration for this session. Use this when creating a new assistant configuration.
If assistantId is provided, this will be ignored. |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--assistant-id` | `string` | No | This is the ID of the assistant associated with this session. Use this when referencing an existing assistant. |
| `--assistant-overrides` | `object` | No | These are the overrides for the assistant configuration.
Use this to provide variable values and other overrides when using assistantId.
Variable substitution will be applied to the assistant's messages and other text-based fields. |
| `--assistant-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--assistant-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--assistant-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customer` | `object` | No | This is the customer information associated with this session. |
| `--customer.assistant-overrides` | `object` | No | These are the overrides for the assistant's settings and template variables specific to this customer.
This allows customization of the assistant's behavior for individual customers in batch calls. |
| `--customer.assistant-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--customer.assistant-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--customer.assistant-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--customer.assistant-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--customer.assistant-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--customer.assistant-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--customer.assistant-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--customer.assistant-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--customer.assistant-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--customer.assistant-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--customer.assistant-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--customer.assistant-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--customer.assistant-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--customer.assistant-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--customer.assistant-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--customer.assistant-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--customer.assistant-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--customer.assistant-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--customer.assistant-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--customer.assistant-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--customer.assistant-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--customer.assistant-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--customer.assistant-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--customer.assistant-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--customer.assistant-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--customer.assistant-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--customer.assistant-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--customer.assistant-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--customer.assistant-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--customer.assistant-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--customer.assistant-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--customer.assistant-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--customer.assistant-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customer.email` | `string` | No | This is the email of the customer. |
| `--customer.extension` | `string` | No | This is the extension that will be dialed after the call is answered. |
| `--customer.external-id` | `string` | No | This is the external ID of the customer. |
| `--customer.name` | `string` | No | This is the name of the customer. This is just for your own reference.

For SIP inbound calls, this is extracted from the `From` SIP header with format `"Display Name" <sip:username@domain>`. |
| `--customer.number` | `string` | No | This is the number of the customer. |
| `--customer.number-e164-check-enabled` | `boolean` | No | This is the flag to toggle the E164 check for the `number` field. This is an advanced property which should be used if you know your use case requires it.

Use cases:
- `false`: To allow non-E164 numbers like `+001234567890`, `1234`, or `abc`. This is useful for dialing out to non-E164 numbers on your SIP trunks.
- `true` (default): To allow only E164 numbers like `+14155551234`. This is standard for PSTN calls.

If `false`, the `number` is still required to only contain alphanumeric characters (regex: `/^\+?[a-zA-Z0-9]+$/`).

@default true (E164 check is enabled) |
| `--customer.sip-uri` | `string` | No | This is the SIP URI of the customer. |
| `--customer.squad-overrides` | `object` | No | These are the overrides applied when the call targets a `squadId`. Mirrors
the call-level `squadOverrides` — use this instead of `assistantOverrides`
when the campaign or call is squad-based. |
| `--customer.squad-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--customer.squad-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--customer.squad-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--customer.squad-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--customer.squad-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--customer.squad-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--customer.squad-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--customer.squad-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--customer.squad-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--customer.squad-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--customer.squad-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--customer.squad-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--customer.squad-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--customer.squad-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--customer.squad-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--customer.squad-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--customer.squad-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--customer.squad-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--customer.squad-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--customer.squad-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--customer.squad-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--customer.squad-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--customer.squad-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--customer.squad-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--customer.squad-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--customer.squad-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--customer.squad-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--customer.squad-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--customer.squad-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--customer.squad-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--customer.squad-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--customer.squad-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--customer.squad-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--customer-id` | `string` | No | This is the customerId of the customer associated with this session. |
| `--expiration-seconds` | `number` | No | Session expiration time in seconds. Defaults to 24 hours (86400 seconds) if not set. |
| `--messages` | `string[]` | No | This is an array of chat messages in the session. |
| `--name` | `string` | No | This is a user-defined name for the session. Maximum length is 40 characters. |
| `--phone-number` | `object` | No | This is the phone number configuration for this session. |
| `--phone-number.assistant-id` | `string` | No | This is the assistant that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId` nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number.fallback-destination` | `string` | No | This is the fallback destination an inbound call will be transferred to if:
1. `assistantId` is not set
2. `squadId` is not set
3. and, `assistant-request` message to the `serverUrl` fails

If this is not set and above conditions are met, the inbound call is hung up with an error message. |
| `--phone-number.hooks` | `string[]` | No | This is the hooks that will be used for incoming calls to this phone number. |
| `--phone-number.name` | `string` | No | This is the name of the phone number. This is just for your own reference. |
| `--phone-number.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server
2. phoneNumber.server
3. org.server |
| `--phone-number.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--phone-number.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--phone-number.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--phone-number.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--phone-number.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--phone-number.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--phone-number.server.url` | `string` | No | This is where the request will be sent. |
| `--phone-number.sms-enabled` | `boolean` | No | Controls whether Vapi sets the messaging webhook URL on the Twilio number during import.

If set to `false`, Vapi will not update the Twilio messaging URL, leaving it as is.
If `true` or omitted (default), Vapi will configure both the voice and messaging URLs.

@default true |
| `--phone-number.squad-id` | `string` | No | This is the squad that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId`, nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number.twilio-account-sid` | `string` | No | This is your Twilio Account SID that will be used to handle this phone number. |
| `--phone-number.twilio-api-key` | `string` | No | This is the Twilio API Key that will be used to handle this phone number. If AuthToken is provided, this will be ignored. |
| `--phone-number.twilio-api-secret` | `string` | No | This is the Twilio API Secret that will be used to handle this phone number. If AuthToken is provided, this will be ignored. |
| `--phone-number.twilio-auth-token` | `string` | No | This is the Twilio Auth Token that will be used to handle this phone number. |
| `--phone-number.twilio-phone-number` | `string` | No | These are the digits of the phone number you own on your Twilio. |
| `--phone-number.workflow-id` | `string` | No | This is the workflow that will be used for incoming calls to this phone number.

If neither `assistantId`, `squadId`, nor `workflowId` is set, `assistant-request` will be sent to your Server URL. Check `ServerMessage` and `ServerMessageResponse` for the shape of the message and response that is expected. |
| `--phone-number-id` | `string` | No | This is the ID of the phone number associated with this session. |
| `--squad` | `object` | No | This is the squad configuration for this session. Use this when creating a new squad configuration.
If squadId is provided, this will be ignored. |
| `--squad.members` | `object[]` | No | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--squad.members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--squad.members-overrides.analysis-plan` | `string` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--squad.members-overrides.artifact-plan` | `string` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--squad.members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--squad.members-overrides.background-speech-denoising-plan` | `string` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--squad.members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--squad.members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--squad.members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--squad.members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--squad.members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--squad.members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--squad.members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--squad.members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--squad.members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--squad.members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--squad.members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--squad.members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--squad.members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--squad.members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--squad.members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--squad.members-overrides.monitor-plan` | `string` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--squad.members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--squad.members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--squad.members-overrides.server` | `string` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--squad.members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--squad.members-overrides.start-speaking-plan` | `string` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--squad.members-overrides.stop-speaking-plan` | `string` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--squad.members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--squad.members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--squad.members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--squad.members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--squad.members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--squad.members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--squad.members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--squad.name` | `string` | No | This is the name of the squad. |
| `--squad-id` | `string` | No | This is the squad ID associated with this session. Use this when referencing an existing squad. |
| `--status` | `active | completed` | No | This is the current status of the session. Can be either 'active' or 'completed'. |

#### `vapi sessions delete` `[BETA]`

Delete Session

`DELETE /session/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi sessions get` `[BETA]`

Get Session

`GET /session/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi sessions list` `[BETA]`

List Sessions

`GET /session`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | This is the unique identifier for the session to filter by. |
| `--name` | `string` | No | This is the name of the customer. This is just for your own reference.

For SIP inbound calls, this is extracted from the `From` SIP header with format `"Display Name" <sip:username@domain>`. |
| `--assistant-id` | `string` | No | This is the ID of the assistant to filter sessions by. |
| `--assistant-id-any` | `string` | No | Filter by multiple assistant IDs. Provide as comma-separated values. |
| `--squad-id` | `string` | No | This is the ID of the squad to filter sessions by. |
| `--workflow-id` | `string` | No | This is the ID of the workflow to filter sessions by. |
| `--number-e164-check-enabled` | `boolean` | No | This is the flag to toggle the E164 check for the `number` field. This is an advanced property which should be used if you know your use case requires it.

Use cases:
- `false`: To allow non-E164 numbers like `+001234567890`, `1234`, or `abc`. This is useful for dialing out to non-E164 numbers on your SIP trunks.
- `true` (default): To allow only E164 numbers like `+14155551234`. This is standard for PSTN calls.

If `false`, the `number` is still required to only contain alphanumeric characters (regex: `/^\+?[a-zA-Z0-9]+$/`).

@default true (E164 check is enabled) |
| `--extension` | `string` | No | This is the extension that will be dialed after the call is answered. |
| `--assistant-overrides` | `string` | No | These are the overrides for the assistant's settings and template variables specific to this customer.
This allows customization of the assistant's behavior for individual customers in batch calls. |
| `--squad-overrides` | `string` | No | These are the overrides applied when the call targets a `squadId`. Mirrors
the call-level `squadOverrides` — use this instead of `assistantOverrides`
when the campaign or call is squad-based. |
| `--number` | `string` | No | This is the number of the customer. |
| `--sip-uri` | `string` | No | This is the SIP URI of the customer. |
| `--email` | `string` | No | This is the email of the customer. |
| `--external-id` | `string` | No | This is the external ID of the customer. |
| `--customer-number-any` | `string` | No | Filter by any of the specified customer phone numbers (comma-separated). |
| `--id-any` | `string` | No | Filter by multiple session IDs. Provide as comma-separated values. |
| `--phone-number-id` | `string` | No | This will return sessions with the specified phoneNumberId. |
| `--phone-number-id-any` | `string[]` | No | This will return sessions with any of the specified phoneNumberIds. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi sessions update` `[BETA]`

Update Session

`PATCH /session/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--expiration-seconds` | `number` | No | Session expiration time in seconds. Defaults to 24 hours (86400 seconds) if not set. |
| `--messages` | `string[]` | No | This is the updated array of chat messages. |
| `--name` | `string` | No | This is the new name for the session. Maximum length is 40 characters. |
| `--status` | `active | completed` | No | This is the new status for the session. |

---

### `vapi simulation-personalities`

#### `vapi simulation-personalities create`

Creates a personality, the AI tester's configuration used in simulations.

`POST /eval/simulation/personality`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | Yes | The assistant configuration for the AI tester: the model, voice, and system prompt that determine how the AI tester behaves during the conversation. |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--name` | `string` | Yes | The display name of the personality, for example `Impatient customer`. |
| `--path` | `string` | No | Optional folder path for organizing personalities.
Supports up to 3 levels (e.g., "dept/feature/variant").
Maps to GitOps resource folder structure. |

#### `vapi simulation-personalities delete`

Delete Personality

`DELETE /eval/simulation/personality/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the personality. |

#### `vapi simulation-personalities get`

Get Personality

`GET /eval/simulation/personality/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the personality. |

#### `vapi simulation-personalities list`

Returns the personalities for the authenticated organization.

`GET /eval/simulation/personality`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi simulation-personalities update`

Updates the specified personality. Changes apply to future runs.

`PATCH /eval/simulation/personality/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the personality. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant` | `object` | No | Complete assistant replacement. Omitted credentials and redacted server secrets are preserved when their endpoint URL is unchanged. Send credentials: [] to clear credentials; omit a server container to remove it. |
| `--assistant.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--assistant.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--assistant.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--assistant.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--assistant.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--assistant.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--assistant.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--assistant.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--assistant.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--assistant.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--assistant.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--assistant.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--assistant.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--assistant.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--assistant.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--assistant.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--assistant.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--assistant.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--assistant.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--assistant.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--assistant.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--assistant.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--assistant.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--assistant.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--assistant.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--assistant.compliance-plan` | `object` | No | Controls HIPAA and PCI requirements, transcript security filtering, and recording-consent handling for assistant calls. |
| `--assistant.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--assistant.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--assistant.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--assistant.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--assistant.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--assistant.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--assistant.end-call-message` | `string` | No | This is the message that the assistant will say if it ends the call.

If unspecified, it will hang up without saying anything. |
| `--assistant.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--assistant.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--assistant.first-message-interruptions-enabled` | `boolean` | No |  |
| `--assistant.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--assistant.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--assistant.keypad-input-plan` | `object` | No | Controls collection of dual-tone multi-frequency (DTMF) keypad input, including enablement, processing timeout, and delimiters. |
| `--assistant.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--assistant.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--assistant.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--assistant.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--assistant.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--assistant.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--assistant.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--assistant.model` | `string` | No | These are the options for the assistant's LLM. |
| `--assistant.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--assistant.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--assistant.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--assistant.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--assistant.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--assistant.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--assistant.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--assistant.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--assistant.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--assistant.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--assistant.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--assistant.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--assistant.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--assistant.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--assistant.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--assistant.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--assistant.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--assistant.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--assistant.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--assistant.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--assistant.server.url` | `string` | No | This is where the request will be sent. |
| `--assistant.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--assistant.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--assistant.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--assistant.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--assistant.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--assistant.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--assistant.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--assistant.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--assistant.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--assistant.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--assistant.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--assistant.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--assistant.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--assistant.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--assistant.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--assistant.voice` | `string` | No | These are the options for the assistant's voice. |
| `--assistant.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--assistant.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--name` | `string` | No | This is the name of the personality. |
| `--path` | `string` | No | Optional folder path for organizing personalities.
Supports up to 3 levels (e.g., "dept/feature/variant").
Set to null to remove from folder. |

---

### `vapi simulation-runs`

#### `vapi simulation-runs cancel`

Cancel Simulation Run

`PATCH /eval/simulation/run/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation run. |

#### `vapi simulation-runs cancel-item`

Cancel Simulation Run Item

`PATCH /eval/simulation/run/{id}/item/{itemId}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the simulation run. |
| `--item-id` | `string` | Yes | The unique identifier of the run item. |

#### `vapi simulation-runs create`

Create Simulation Run

`POST /eval/simulation/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--idempotency-key` | `string` | No | Makes the request safe to retry. A retry with the same key and the same body returns the run the first request created, with `reused: true`, instead of starting another. Reusing a key with a different body returns 409. Up to 255 printable ASCII characters, scoped to your organization; a key stays bound to its run while the run exists. |
| `--user-agent` | `string` | No | Identifies the client starting the simulation run |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--include-target-structured-outputs` | `boolean` | No | Generate directly attached target structured outputs. Default false. Enabled extraction may incur additional model charges. |
| `--iterations` | `number` | No | Number of times to run each simulation (default: 1) |
| `--simulations` | `string[]` | Yes | Array of simulations and/or suites to run |
| `--target` | `string` | Yes | Target to test against |
| `--transport` | `object` | No | Transport configuration for the simulation runs |
| `--transport.provider` | `vapi.websocket | vapi.webchat` | No | Transport provider for the simulation run |

#### `vapi simulation-runs generate-suggestions`

Generates AI suggestions for improving the assistant or squad's system prompt, tools, and scenarios, based on the specified run item.

`POST /eval/simulation/run/{id}/item/{itemId}/generate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the simulation run. |
| `--item-id` | `string` | Yes | The unique identifier of the run item. |
| `--force` | `string` | Yes | Set to the string `true` to regenerate improvement suggestions even if they already exist. |
| `--persist` | `string` | No |  |

#### `vapi simulation-runs get`

Returns the specified simulation run, including its status and item counts.

`GET /eval/simulation/run/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation run. |

#### `vapi simulation-runs get-item`

Returns the specified run item, including its evaluation results and the ID of the call that ran it.

`GET /eval/simulation/run/{id}/item/{itemId}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes | The unique identifier of the simulation run. |
| `--item-id` | `string` | Yes | The unique identifier of the run item. |

#### `vapi simulation-runs list`

Returns the simulation runs for the authenticated organization.

`GET /eval/simulation/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--suite-id` | `string (uuid)[]` | No | Filter by simulation suite ids |
| `--status` | `queued | running | ended` | No | Filter by status |
| `--filter-status` | `passed | failed | running` | No | Filter by aggregate run result status |
| `--target-type` | `assistant | squad` | No | Filter by target type |
| `--target-id` | `string (uuid)` | No | Filter by target id |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi simulation-runs list-items`

List Simulation Run Items

`GET /eval/simulation/run/{id}/item`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation run. |
| `--simulation-id` | `string (uuid)` | No | Filters run items to a specific simulation. |
| `--run-id` | `string (uuid)` | No | Filters run items to a specific run. |
| `--status` | `queued | running | evaluating | passed | failed | canceled` | No | Filters run items by status. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

---

### `vapi simulation-scenarios`

#### `vapi simulation-scenarios create`

Creates a scenario, the AI tester's intent plus the success criteria that score a run.

`POST /eval/simulation/scenario`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--evaluations` | `object[]` | Yes | The checks that decide whether a run passes. Each evaluation compares a structured output against an expected value. At least one evaluation is required to run. |
| `--hooks` | `string[]` | No | Hooks to run on simulation lifecycle events |
| `--instructions` | `string` | Yes | What the AI tester should try to accomplish in the conversation. Write it as the AI tester's goal, for example `Book an appointment for next week and confirm the time.` |
| `--latency-expectations` | `object[]` | No | Latency ceilings for voice simulations. Each expectation aggregates the
target call's per-turn latencies and fails the simulation (when required)
if the aggregated value exceeds its threshold. Skipped for chat simulations
and GPT Live targets; on any other voice simulation, a metric that no turn
measured fails. |
| `--name` | `string` | Yes | The display name of the scenario, for example `Book an appointment`. |
| `--path` | `string` | No | Optional folder path for organizing scenarios.
Supports up to 3 levels (e.g., "dept/feature/variant").
Maps to GitOps resource folder structure. |
| `--target-overrides` | `object` | No | Overrides to inject into the simulated target assistant or squad |
| `--target-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--target-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--target-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--target-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--target-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--target-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--target-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--target-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--target-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--target-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--target-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--target-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--target-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--target-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--target-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--target-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--target-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--target-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--target-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--target-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--target-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--target-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--target-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--target-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--target-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--target-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--target-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--target-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--target-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--target-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--target-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--target-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--target-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--target-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--target-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--target-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--target-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--target-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--target-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--target-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--target-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--target-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--target-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--target-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--target-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--target-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--target-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--target-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--target-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--target-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--target-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--target-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--target-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--target-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--target-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--target-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--target-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--target-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--target-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--target-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--target-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--target-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--target-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--target-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--target-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--target-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--target-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--target-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--target-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--target-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--target-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--target-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--target-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--target-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--target-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--target-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--target-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--target-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--target-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--target-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--target-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--target-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--target-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--target-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--target-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--target-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--target-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--target-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--target-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--target-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--tool-mocks` | `object[]` | No | Mock results for the assistant or squad's tools during the simulation, so the run stays deterministic without calling real services. |
| `--transcript-replay` | `object` | No | This turns the scenario into a transcription test: a recording is streamed
into the target's call in place of a simulated caller, and the target's
transcript is scored against an answer key. |
| `--transcript-replay.answer-key` | `object` | No | This is the answer key, inline. Supply this or `answerKeyUrl`, not both.
Organizations with HIPAA, PCI or zero data retention enabled must use
`answerKeyUrl`, so no answer key is stored. |
| `--transcript-replay.answer-key.key-values` | `object[]` | No | These are values the transcript must carry, each scored exact, near or
missed. |
| `--transcript-replay.answer-key.transcript` | `string` | No | This is the verbatim transcript of everything the recording contains. A
mixed recording of both parties needs both parties' words, in order. At
most 30,000 words. |
| `--transcript-replay.answer-key-url` | `string` | No | This is the HTTPS URL of a JSON answer key with the same shape as
`answerKey`, fetched when each run starts and never stored. |
| `--transcript-replay.recording-url` | `string` | No | This is the HTTPS URL of the recording, fetched when each run starts and
never stored. Use a presigned URL that stays valid until the run executes.
WAV, MP3, FLAC and OGG are supported; MP4 and M4A only when the file was
written for streaming. |

#### `vapi simulation-scenarios delete`

Delete Scenario

`DELETE /eval/simulation/scenario/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the scenario. |

#### `vapi simulation-scenarios get`

Get Scenario

`GET /eval/simulation/scenario/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the scenario. |

#### `vapi simulation-scenarios list`

Returns the scenarios for the authenticated organization.

`GET /eval/simulation/scenario`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id-any` | `string[]` | No | Return only scenarios matching the provided ids |
| `--name` | `string` | No | Search by scenario name |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi simulation-scenarios update`

Update Scenario

`PATCH /eval/simulation/scenario/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the scenario. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--evaluations` | `object[]` | No | This is the evaluation plan for the simulation.
Each item defines a structured output to extract, or with `transcriptReplay` a built-in metric, and evaluates it
against an expected value. |
| `--hooks` | `string[]` | No | Hooks to run on simulation lifecycle events |
| `--instructions` | `string` | No | This is the script/instructions for the tester to follow during the simulation. |
| `--latency-expectations` | `object[]` | No | Latency ceilings for voice simulations. Omit to leave unchanged; send an
empty array to remove all latency expectations. |
| `--name` | `string` | No | This is the name of the scenario. |
| `--path` | `string` | No | Optional folder path for organizing scenarios.
Supports up to 3 levels (e.g., "dept/feature/variant").
Set to null to remove from folder. |
| `--target-overrides` | `object` | No | Complete override replacement. Omitted credentials and redacted server secrets are preserved when their endpoint URL is unchanged. Send credentials: [] to clear credentials; omit a server container to remove it. |
| `--target-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--target-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--target-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--target-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--target-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--target-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--target-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--target-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--target-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--target-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--target-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--target-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--target-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--target-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--target-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--target-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--target-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--target-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--target-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--target-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--target-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--target-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--target-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--target-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--target-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--target-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--target-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--target-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--target-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--target-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--target-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--target-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--target-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--target-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--target-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--target-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--target-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--target-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--target-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--target-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--target-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--target-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--target-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--target-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--target-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--target-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--target-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--target-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--target-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--target-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--target-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--target-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--target-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--target-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--target-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--target-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--target-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--target-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--target-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--target-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--target-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--target-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--target-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--target-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--target-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--target-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--target-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--target-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--target-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--target-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--target-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--target-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--target-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--target-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--target-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--target-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--target-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--target-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--target-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--target-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--target-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--target-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--target-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--target-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--target-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--target-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--target-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--target-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--target-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--target-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--target-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--target-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--tool-mocks` | `object[]` | No |  |
| `--transcript-replay` | `object` | No | Transcript replay settings. Omit to leave unchanged; send null to turn the
scenario back into a normal simulation, which then needs instructions and
at least one evaluation. Turning a scenario into a replay needs
`evaluations: []` in the same request. |
| `--transcript-replay.answer-key` | `object` | No | This is the answer key, inline. Supply this or `answerKeyUrl`, not both.
Organizations with HIPAA, PCI or zero data retention enabled must use
`answerKeyUrl`, so no answer key is stored. |
| `--transcript-replay.answer-key.key-values` | `object[]` | No | These are values the transcript must carry, each scored exact, near or
missed. |
| `--transcript-replay.answer-key.transcript` | `string` | No | This is the verbatim transcript of everything the recording contains. A
mixed recording of both parties needs both parties' words, in order. At
most 30,000 words. |
| `--transcript-replay.answer-key-url` | `string` | No | This is the HTTPS URL of a JSON answer key with the same shape as
`answerKey`, fetched when each run starts and never stored. |
| `--transcript-replay.recording-url` | `string` | No | This is the HTTPS URL of the recording, fetched when each run starts and
never stored. Use a presigned URL that stays valid until the run executes.
WAV, MP3, FLAC and OGG are supported; MP4 and M4A only when the file was
written for streaming. |

---

### `vapi simulation-suites`

#### `vapi simulation-suites create`

Creates a simulation suite, a group of simulations that run together.

`POST /eval/simulation/suite`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The display name of the suite. |
| `--path` | `string` | No | Optional folder path for organizing simulation suites.
Supports up to 3 levels (e.g., "dept/feature/variant").
Maps to GitOps resource folder structure. |
| `--simulation-ids` | `string[]` | Yes | The IDs of the simulations included in the suite. |
| `--slack-webhook-url` | `string` | No | A Slack incoming-webhook URL notified when the suite runs. |
| `--target-assignments` | `object[]` | No | The assistants or squads the suite's simulations run against. |

#### `vapi simulation-suites delete`

Delete Simulation Suite

`DELETE /eval/simulation/suite/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation suite. |

#### `vapi simulation-suites draft-requirements`

Generate draft test requirements from an assistant's prompt, tools, and handoff configuration. The response includes numbered requirements describing expected behavior and open questions about behavior that needs clarification. Use this endpoint before generating a simulation suite.

Review the requirements and resolve any open questions. To revise a draft, send it as `previousDraft` together with natural-language `feedback` describing the changes or answers. Once the requirements are ready, pass them to `POST /eval/simulation/onboarding/suite`.

Requests can take up to 2 minutes. Each organization can draft requirements 60 times per UTC day, shared with the dashboard. A 429 `SIMULATION_ONBOARDING_QUOTA_EXCEEDED` response means the daily limit has been reached. Wait until the limit resets at 00:00 UTC before retrying.

`POST /eval/simulation/onboarding/requirements`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string (uuid)` | Yes | Assistant to draft requirements for. |
| `--feedback` | `string` | No | Natural-language instructions for revising the requirements in `previousDraft`, including answers to open questions. Required when `previousDraft` is provided. |
| `--previous-draft` | `object` | No | The draft being revised, exactly as this endpoint returned it. Send it with `feedback`. |
| `--previous-draft.change-note` | `string` | No | What changed since the previous draft. |
| `--previous-draft.open-questions` | `object[]` | No | Questions about ambiguous or missing assistant behavior to resolve before generating a simulation suite. |
| `--previous-draft.requirements` | `object[]` | No | Draft test requirements describing the expected assistant behavior. Review and refine these before generating a simulation suite. |
| `--previous-draft.sources` | `string[]` | No | What the draft was based on, e.g. the prompt and tools. |
| `--previous-draft.version` | `number` | No | Draft version, 1 for a first draft. |

#### `vapi simulation-suites duplicate`

Duplicate simulation suite

`POST /eval/simulation/suite/{id}/duplicate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier for the resource. |

#### `vapi simulation-suites generate`

Generate and save a simulation suite from reviewed test requirements, and assign it to an assistant. First draft requirements with `POST /eval/simulation/onboarding/requirements`. The response includes the saved suite, its simulations, and requirement coverage, including any gaps.

Requests can take up to 3 minutes. Set a client timeout of at least 200 seconds.

Use a unique `idempotencyKey` for each suite generation request. Retrying with the same key does not create a duplicate suite:
- On a timeout or a 5xx (502, 504, 524), retry with the same key. You get the saved suite, a 409 while it is still generating, or a fresh generation if the first one never saved.
- On a 409 `SIMULATION_ONBOARDING_GENERATION_IN_PROGRESS`, the first request is still generating. Wait `Retry-After` seconds (15) and retry with the same key.
- On a 409 `SIMULATION_ONBOARDING_IDEMPOTENCY_KEY_REUSED`, the key was used for a different assistant or requirements. Send a new key.

Review the generated simulations and coverage gaps. Revise the suite with `PATCH /eval/simulation/onboarding/suite/{suiteId}`, then run it with `POST /eval/simulation/run`.

Each organization can generate 20 suites per UTC day, shared with the dashboard, and 2 at a time. A retry that returns a saved suite does not count toward these limits. On a 429 `SIMULATION_ONBOARDING_CONCURRENCY_LIMITED`, wait `Retry-After` seconds (30) before retrying. On a 429 `SIMULATION_ONBOARDING_QUOTA_EXCEEDED`, wait until the daily limit resets at 00:00 UTC before retrying.

`POST /eval/simulation/onboarding/suite`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-id` | `string (uuid)` | Yes | Assistant the suite tests and is assigned to. |
| `--idempotency-key` | `string` | Yes | A unique key for this suite generation request. Retrying with the same key returns the saved suite, or a 409 while generation is in progress. Use a new key for a different assistant or requirements. |
| `--requirements` | `object[]` | Yes | The reviewed test requirements to generate simulations for, from the requirements draft. Each requirement must have a unique id. |

#### `vapi simulation-suites get`

Get Simulation Suite

`GET /eval/simulation/suite/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation suite. |

#### `vapi simulation-suites list`

Returns the simulation suites for the authenticated organization.

`GET /eval/simulation/suite`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--assistant-id` | `string (uuid)[]` | No | Filter by any assigned assistant ID. Supplying both assistant and squad filters requires both to match. |
| `--squad-id` | `string (uuid)[]` | No | Filter by any assigned squad ID. Supplying both assistant and squad filters requires both to match. |
| `--name` | `string` | No | Search by simulation suite name |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi simulation-suites revise`

Revise a suite created by `POST /eval/simulation/onboarding/suite`. Remove simulations, rewrite scenarios using natural-language instructions, or set `retryFailed` to regenerate scenarios that failed or exceeded generation limits. The response includes the updated suite and requirement coverage.

Requests can take up to 2 minutes.

Send a new `patchKey` for each edit. Replaying an applied key changes nothing and returns the current suite, with `failedEditSimulationIds` listing the simulations that edit could not rewrite, so retry a timeout or a 5xx with the same key. A suite remembers its last 50 keys, so never reuse one.

Each organization can make 60 edits per UTC day, shared with the dashboard. Requests that only remove simulations and replays of applied edits do not count toward this limit. On a 429 `SIMULATION_ONBOARDING_QUOTA_EXCEEDED`, wait until the daily limit resets at 00:00 UTC before retrying.

`PATCH /eval/simulation/onboarding/suite/{suiteId}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--suite-id` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--edits` | `object[]` | No | Simulations to rewrite in place, at most one edit per simulation: put every change for a simulation in one instruction. |
| `--patch-key` | `string` | Yes | A new key for each edit. Replaying an applied key changes nothing and returns the current suite. A suite remembers its last 50 keys, so never reuse one. |
| `--remove-simulation-ids` | `string (uuid)[]` | No | Simulations to take out of the suite. They are unlinked, not deleted. |
| `--retry-failed` | `boolean` | No | Regenerate the scenarios that failed or did not fit when the suite was generated. |

#### `vapi simulation-suites update`

Update Simulation Suite

`PATCH /eval/simulation/suite/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation suite. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | This is the name of the simulation suite. |
| `--path` | `string` | No | Optional folder path for organizing simulation suites.
Supports up to 3 levels (e.g., "dept/feature/variant").
Set to null to remove from folder. |
| `--simulation-ids` | `string[]` | No | This is the list of simulation IDs to include in the suite (replaces existing). |
| `--slack-webhook-url` | `string` | No | This is the Slack webhook URL for notifications. |
| `--target-assignments` | `object[]` | No | Optional assistant or squad assignments (replaces existing). |

---

### `vapi simulations`

#### `vapi simulations create`

Creates a simulation by pairing a scenario with a personality.

`POST /eval/simulation`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | Optional display name for the simulation. |
| `--path` | `string` | No | Optional folder path for organizing simulations.
Supports up to 3 levels (e.g., "dept/feature/variant").
Maps to GitOps resource folder structure. |
| `--personality-id` | `string (uuid)` | Yes | The ID of the personality the AI tester uses. |
| `--scenario-id` | `string (uuid)` | Yes | The ID of the scenario to run. |

#### `vapi simulations delete`

Delete Simulation

`DELETE /eval/simulation/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation. |

#### `vapi simulations get`

Get Simulation

`GET /eval/simulation/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation. |

#### `vapi simulations get-concurrency`

Returns the organization's simulation concurrency limit, the number of active simulations, and how many more can start.

`GET /eval/simulation/concurrency`

#### `vapi simulations list`

Returns the simulations for the authenticated organization.

`GET /eval/simulation`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id-any` | `string[]` | No | Return only simulations matching the provided ids |
| `--standalone-only` | `boolean` | No | Only include simulations that are not part of a suite |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi simulations update`

Update Simulation

`PATCH /eval/simulation/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the simulation. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | This is an optional friendly name for the simulation. |
| `--path` | `string` | No | Optional folder path for organizing simulations.
Supports up to 3 levels (e.g., "dept/feature/variant").
Set to null to remove from folder. |
| `--personality-id` | `string (uuid)` | No | This is the ID of the personality to use for this simulation. |
| `--scenario-id` | `string (uuid)` | No | This is the ID of the scenario to use for this simulation. |

---

### `vapi squads`

#### `vapi squads create`

Creates a squad that coordinates multiple assistants and their handoffs during a conversation.

`POST /squad`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--members` | `object[]` | Yes | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--members-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--members-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--members-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--members-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--members-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--members-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--members-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--members-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--members-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--members-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--members-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--members-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--members-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--members-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--members-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--members-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--members-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--members-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--members-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--members-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--members-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--members-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--members-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--members-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--members-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--members-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--members-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--members-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--members-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--members-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--members-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--members-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--members-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--members-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--members-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--members-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--members-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--members-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--members-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--members-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--members-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--members-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--members-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--members-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--members-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--members-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--members-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--members-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--members-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--members-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--members-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--members-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--members-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--members-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--members-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--members-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--members-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--members-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--members-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--members-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--members-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--members-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--members-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--members-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--name` | `string` | No | This is the name of the squad. |

#### `vapi squads delete`

Delete Squad

`DELETE /squad/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the squad. |

#### `vapi squads get`

Get Squad

`GET /squad/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the squad. |

#### `vapi squads list`

Returns squads for the authenticated organization. Filter results by creation or update timestamps and limit the number returned.

`GET /squad`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id-any` | `string[]` | No | Return only squads matching the provided ids |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi squads update`

Updates the specified fields of the squad identified by its ID.

`PATCH /squad/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the squad. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--members` | `object[]` | Yes | This is the list of assistants that make up the squad.

The call will start with the first assistant in the list. |
| `--members-overrides` | `object` | No | This can be used to override all the assistants' settings and provide values for their template variables.

Both `membersOverrides` and `members[n].assistantOverrides` can be used together. First, `members[n].assistantOverrides` is applied. Then, `membersOverrides` is applied as a global override. |
| `--members-overrides.analysis-plan` | `object` | No | This is the plan for analysis of assistant's calls. Stored in `call.analysis`. |
| `--members-overrides.analysis-plan.min-messages-threshold` | `number` | No | The minimum number of messages required to run the analysis plan.
If the number of messages is less than this, analysis will be skipped.

@default 2 |
| `--members-overrides.analysis-plan.outcome-ids` | `string[]` | No | This is an array of outcome UUIDs to be calculated during analysis.
The outcomes will be calculated and stored in `call.analysis.outcomes`. |
| `--members-overrides.analysis-plan.structured-data-multi-plan` | `object[]` | No | This is an array of structured data plan catalogs. Each entry includes a `key` and a `plan` for generating the structured data from the call. This outputs to `call.analysis.structuredDataMulti`. |
| `--members-overrides.analysis-plan.structured-data-plan` | `string` | No | This is the plan for generating the structured data from the call. This outputs to `call.analysis.structuredData`. |
| `--members-overrides.analysis-plan.success-evaluation-plan` | `string` | No | This is the plan for generating the success evaluation of the call. This outputs to `call.analysis.successEvaluation`. |
| `--members-overrides.analysis-plan.summary-plan` | `string` | No | This is the plan for generating the summary of the call. This outputs to `call.analysis.summary`. |
| `--members-overrides.artifact-plan` | `object` | No | This is the plan for artifacts generated during assistant's calls. Stored in `call.artifact`. |
| `--members-overrides.artifact-plan.full-message-history-enabled` | `boolean` | No | This determines whether the artifact contains the full message history, even after handoff context engineering. Defaults to false. |
| `--members-overrides.artifact-plan.logging-enabled` | `boolean` | No | This determines whether the call logs are enabled. Defaults to true.

@default true |
| `--members-overrides.artifact-plan.logging-path` | `string` | No | This is the path where the call logs will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the call logs to a specific path, set this to the path. Example: `/my-assistant-logs`.
- If you want to upload the call logs to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.logging-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call logs when storage credentials are configured.

When set to false, logs will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store logs on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for logs when available.

If your organization has ZDR (zero data retention) or PCI enabled, logs are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.pcap-enabled` | `boolean` | No | This determines whether the SIP packet capture is enabled. Defaults to true. Only relevant for `phone` type calls where phone number's provider is `vapi` or `byo-phone-number`.

You can find the packet capture at `call.artifact.pcapUrl` after the call is ended.

@default true |
| `--members-overrides.artifact-plan.pcap-s3-path-prefix` | `string` | No | This is the path where the SIP packet capture will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the packet capture to a specific path, set this to the path. Example: `/my-assistant-captures`.
- If you want to upload the packet capture to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.pcap-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for SIP packet captures when storage credentials are configured.

When set to false, packet captures will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store packet captures on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for packet captures when available.

If your organization has ZDR (zero data retention) or PCI enabled, packet captures are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.recording-enabled` | `boolean` | No | This determines whether assistant's calls are recorded. Defaults to true.

Usage:
- If you don't want to record the calls, set this to false.
- If you want to record the calls when `assistant.hipaaEnabled` (deprecated) or `assistant.compliancePlan.hipaaEnabled` explicity set this to true and make sure to provide S3 or GCP credentials on the Provider Credentials page in the Dashboard.

You can find the recording at `call.artifact.recordingUrl` and `call.artifact.stereoRecordingUrl` after the call is ended.

@default true |
| `--members-overrides.artifact-plan.recording-format` | `wav;l16 | mp3` | No | This determines the format of the recording. Defaults to `wav;l16`.

@default 'wav;l16' |
| `--members-overrides.artifact-plan.recording-path` | `string` | No | This is the path where the recording will be uploaded. This is only used if you have provided S3 or GCP credentials on the Provider Credentials page in the Dashboard.

If credential.s3PathPrefix or credential.bucketPlan.path is set, this will append to it.

Usage:
- If you want to upload the recording to a specific path, set this to the path. Example: `/my-assistant-recordings`.
- If you want to upload the recording to the root of the bucket, set this to `/`.

@default '/' |
| `--members-overrides.artifact-plan.recording-use-custom-storage-enabled` | `boolean` | No | This determines whether to use custom storage (S3 or GCP) for call recordings when storage credentials are configured.

When set to false, recordings will be stored on Vapi's storage instead of your custom storage, even if you have custom storage credentials configured.

Usage:
- Set to false if you have custom storage configured but want to store recordings on Vapi's storage for this assistant.
- Set to true (or leave unset) to use your custom storage for recordings when available.

If your organization has ZDR (zero data retention) or PCI enabled, recordings are never written to Vapi storage. In that case, false means "do not use my custom storage", so nothing is stored at all.

@default true |
| `--members-overrides.artifact-plan.scorecard-ids` | `string[]` | No | This is an array of scorecard IDs that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--members-overrides.artifact-plan.scorecards` | `object[]` | No | This is the array of scorecards that will be evaluated based on the structured outputs extracted during the call.
The scorecards will be evaluated and the results will be stored in `call.artifact.scorecards` after the call has ended. |
| `--members-overrides.artifact-plan.structured-output-ids` | `string[]` | No | This is an array of structured output IDs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended. |
| `--members-overrides.artifact-plan.structured-outputs` | `object[]` | No | This is an array of transient structured outputs to be calculated during the call.
The outputs will be extracted and stored in `call.artifact.structuredOutputs` after the call is ended.
Use this to provide inline structured output configurations instead of referencing existing ones via structuredOutputIds. |
| `--members-overrides.artifact-plan.transcript-plan` | `string` | No | This is the plan for `call.artifact.transcript`. To disable, set `transcriptPlan.enabled` to false. |
| `--members-overrides.artifact-plan.video-recording-enabled` | `boolean` | No | This determines whether the video is recorded during the call. Defaults to false. Only relevant for `webCall` type.

You can find the video recording at `call.artifact.videoRecordingUrl` after the call is ended.

@default false |
| `--members-overrides.artifact-plan.video-recording-resolution` | `720p | 1080p` | No | Resolution of web call video recordings. Defaults to `720p`.
Older web SDKs still use `720p` when retrying from the client. |
| `--members-overrides.background-sound` | `string` | No | This is the background sound in the call. Default for phone calls is 'office' and default for web calls is 'off'.
Bundled sounds: 'office', 'white-noise', 'city', 'crowd' and 'farm'. GPT Live assistants don't play 'office'.
You can also provide a custom sound by providing a URL to an audio file. |
| `--members-overrides.background-speech-denoising-plan` | `object` | No | This enables filtering of noise and background speech while the user is talking.

Features:
- Smart denoising using Krisp
- Fourier denoising

Smart denoising can be combined with or used independently of Fourier denoising.

Order of precedence:
- Smart denoising
- Fourier denoising |
| `--members-overrides.background-speech-denoising-plan.fourier-denoising-plan` | `string` | No | Whether Fourier denoising is enabled. Note that this is experimental and may not work as expected.

This can be combined with smart denoising, and will be run afterwards. |
| `--members-overrides.background-speech-denoising-plan.smart-denoising-plan` | `string` | No | Whether smart denoising using Krisp is enabled. |
| `--members-overrides.client-messages` | `conversation-update | assistant.speechStarted | function-call | function-call-result | hang | language-changed | metadata | model-output | speech-update | status-update | transcript | tool-calls | tool-calls-result | tool.completed | transfer-update | user-interrupted | voice-input | workflow.node.started | assistant.started | guardrail-event[]` | No | These are the messages that will be sent to your Client SDKs. Default is conversation-update,function-call,hang,model-output,speech-update,status-update,transfer-update,transcript,tool-calls,user-interrupted,voice-input,workflow.node.started,assistant.started. You can check the shape of the messages in ClientMessage schema. |
| `--members-overrides.compliance-plan` | `object` | No | Compliance settings to apply, including HIPAA and PCI behavior, security filtering, and recording consent. |
| `--members-overrides.compliance-plan.hipaa-enabled` | `boolean` | No | When this is enabled, logs, recordings, and transcriptions will be stored in HIPAA-compliant storage. Defaults to false. Only HIPAA-compliant providers will be available for LLM, Voice, and Transcriber respectively. This setting is only honored if the organization is on an Enterprise subscription or has purchased the HIPAA add-on. |
| `--members-overrides.compliance-plan.pci-enabled` | `boolean` | No | When this is enabled, the user will be restricted to use PCI-compliant providers, and no logs or transcripts are stored.
At the end of the call, you will receive an end-of-call-report message to store on your server. Defaults to false. |
| `--members-overrides.compliance-plan.recording-consent-plan` | `string` | No | Controls how recording consent is requested before the assistant joins the call. |
| `--members-overrides.compliance-plan.security-filter-plan` | `string` | No | This is the security filter plan for the assistant. It allows filtering of transcripts for security threats before sending to LLM. |
| `--members-overrides.credential-ids` | `string[]` | No | These are the credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can provide a subset using this. |
| `--members-overrides.credentials` | `string[]` | No | These are dynamic credentials that will be used for the assistant calls. By default, all the credentials are available for use in the call but you can supplement an additional credentials using this. Dynamic credentials override existing credentials. |
| `--members-overrides.end-call-message` | `string` | No | The message the assistant says when it ends the call with the Hang Up tool (`endCall`) and that tool has no messages. If the tool has a `request-start` message, the assistant says that message instead. If this field is unspecified or empty, the assistant says "Goodbye" in the transcriber's language. When an assistant hook runs `endCall`, this field isn't used and the assistant says "Goodbye" in English. |
| `--members-overrides.end-call-phrases` | `string[]` | No | This list contains phrases that, if spoken by the assistant, will trigger the call to be hung up. Case insensitive. |
| `--members-overrides.first-message` | `string` | No | This is the first message that the assistant will say. This can also be a URL to a containerized audio file (mp3, wav, etc.).

If unspecified, assistant will wait for user to speak and use the model to respond once they speak. |
| `--members-overrides.first-message-interruptions-enabled` | `boolean` | No | Set to `true` to allow the user to interrupt the assistant while it speaks the first message. Default is `false`. |
| `--members-overrides.first-message-mode` | `assistant-speaks-first | assistant-speaks-first-with-model-generated-message | assistant-waits-for-user` | No | This is the mode for the first message. Default is 'assistant-speaks-first'.

Use:
- 'assistant-speaks-first' to have the assistant speak first.
- 'assistant-waits-for-user' to have the assistant wait for the user to speak first.
- 'assistant-speaks-first-with-model-generated-message' to have the assistant speak first with a message generated by the model based on the conversation state. (`assistant.model.messages` at call start, `call.messages` at squad transfer points).

@default 'assistant-speaks-first' |
| `--members-overrides.hooks` | `string[]` | No | This is a set of actions that will be performed on certain events. |
| `--members-overrides.keypad-input-plan` | `object` | No | Configuration for collecting and processing DTMF keypad input. |
| `--members-overrides.keypad-input-plan.delimiters` | `# | * | ` | No | This is the delimiter(s) that will be used to process the input.
Can be '#', '*', or an empty array. |
| `--members-overrides.keypad-input-plan.enabled` | `boolean` | No | This keeps track of whether the user has enabled keypad input.
By default, it is off.

@default false |
| `--members-overrides.keypad-input-plan.timeout-seconds` | `number` | No | This is the time in seconds to wait before processing the input.
If the input is not received within this time, the input will be ignored.
If set to "off", the input will be processed when the user enters a delimiter or immediately if no delimiter is used.

@default 2 |
| `--members-overrides.keypad-input-plan.trigger-response-enabled` | `boolean` | No | This determines whether a completed keypad entry triggers an assistant response.

Usage:
- Use `true` to have the assistant respond to the entry.
- Use `false` to add the entry to the conversation history silently. The model reads it on its next turn, for example to pass an ID to a tool. OpenAI Realtime and Gemini speech-to-speech models never receive keypad entries.

With `false`, the entry is tagged with `metadata.keypadEntry` and stays separate from speech in the transcript and in OpenAI-format message history. Anthropic, Google, Mistral, and Perplexity use a newline between the entry and adjacent speech when they share a turn.

In a squad, this follows the active assistant when the entry completes. A half-typed entry carries over and completes under the new assistant's setting. `enabled`, `timeoutSeconds` and `delimiters` come from the first assistant for the whole call.

@default true |
| `--members-overrides.keypad-input-plan.variable-name` | `string` | No | This is the call variable each completed keypad entry is stored in, as a string with leading zeros kept. A later entry replaces the earlier one.

Reference it as `{{variableName}}` in a transfer destination, for example in `sipHeaders`, so the model never has to repeat the digits. A keypad value the caller entered wins over a same-named handoff or transfer tool argument. Other writes to a variable with this name, such as variable extraction, still replace it. The value also appears in the call's `artifact.variableValues`.

In a squad, the active assistant's `variableName` is used when the entry completes. A variable already stored under a previous assistant's name keeps its value.

Not supported on full-duplex (GPT-Live) assistants: the call starts with a warning in the call logs and no variable is stored.

Rules:
- Must start with a letter (a-z, A-Z).
- Subsequent characters can be letters, numbers, or underscores.
- Minimum length of 1 and maximum length of 40. |
| `--members-overrides.max-duration-seconds` | `number` | No | This is the maximum number of seconds that the call will last. When the call reaches this duration, it will be ended.

@default 600 (10 minutes) |
| `--members-overrides.metadata` | `object` | No | This is for metadata you want to store on the assistant. |
| `--members-overrides.model` | `string` | No | These are the options for the assistant's LLM. |
| `--members-overrides.model-output-in-messages-enabled` | `boolean` | No | This determines whether the model's output is used in conversation history rather than the transcription of assistant's speech.

@default false |
| `--members-overrides.monitor-plan` | `object` | No | This is the plan for real-time monitoring of the assistant's calls.

Usage:
- To enable live listening of the assistant's calls, set `monitorPlan.listenEnabled` to `true`.
- To enable live control of the assistant's calls, set `monitorPlan.controlEnabled` to `true`.
- To attach monitors to the assistant, set `monitorPlan.monitorIds` to the set of monitor ids. |
| `--members-overrides.monitor-plan.control-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.controlUrl`.

If `controlAuthenticationEnabled` is `true`, the `call.monitor.controlUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--members-overrides.monitor-plan.control-enabled` | `boolean` | No | This determines whether the assistant's calls allow live control. Defaults to true.

Fetch `call.monitor.controlUrl` to get the live control URL.

To use, send any control message via a POST request to `call.monitor.controlUrl`. Here are the types of controls supported: https://docs.vapi.ai/api-reference/messages/client-inbound-message

@default true |
| `--members-overrides.monitor-plan.listen-authentication-enabled` | `boolean` | No | This enables authentication on the `call.monitor.listenUrl`.

If `listenAuthenticationEnabled` is `true`, the `call.monitor.listenUrl` will require an `Authorization: Bearer <vapi-public-api-key>` header.

@default false |
| `--members-overrides.monitor-plan.listen-enabled` | `boolean` | No | This determines whether the assistant's calls allow live listening. Defaults to true.

Fetch `call.monitor.listenUrl` to get the live listening URL.

@default true |
| `--members-overrides.monitor-plan.monitor-ids` | `string[]` | No | IDs of the monitors attached to the assistant. Use this field for transient assistants or to update the monitors attached to an existing assistant. Defaults to an empty array. |
| `--members-overrides.name` | `string` | No | This is the name of the assistant.

This is required when you want to transfer between assistants in a call. |
| `--members-overrides.observability-plan` | `object` | No | This is the plan for observability of assistant's calls.

Currently, only Langfuse is supported. |
| `--members-overrides.observability-plan.metadata` | `object` | No | This is a JSON object that will be added to the Langfuse trace. Traces can be enriched with metadata to better understand your users, application, and experiments. https://langfuse.com/docs/tracing-features/metadata
By default it includes the call metadata, assistant metadata, and assistant overrides. |
| `--members-overrides.observability-plan.prompt-name` | `string` | No | The name of a Langfuse prompt to link generations to. This enables tracking which prompt version was used for each generation. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--members-overrides.observability-plan.prompt-version` | `number` | No | The version number of the Langfuse prompt to link generations to. Used together with promptName to identify the exact prompt version. https://langfuse.com/docs/prompt-management/features/link-to-traces |
| `--members-overrides.observability-plan.provider` | `langfuse` | No | Routes assistant call observability data to Langfuse. |
| `--members-overrides.observability-plan.tags` | `string[]` | No | This is an array of tags to be added to the Langfuse trace. Tags allow you to categorize and filter traces. https://langfuse.com/docs/tracing-features/tags |
| `--members-overrides.observability-plan.trace-name` | `string` | No | Custom name for the Langfuse trace. Supports Liquid templates.

Available variables:
- {{ call.id }} - Call UUID
- {{ call.type }} - 'inboundPhoneCall', 'outboundPhoneCall', 'webCall'
- {{ assistant.name }} - Assistant name
- {{ assistant.id }} - Assistant ID

Example: "{{ assistant.name }} - {{ call.type }}"

Defaults to call ID if not provided. |
| `--members-overrides.server` | `object` | No | This is where Vapi will send webhooks. You can find all webhooks available along with their shape in ServerMessage schema.

The order of precedence is:

1. assistant.server.url
2. phoneNumber.serverUrl
3. org.serverUrl |
| `--members-overrides.server.backoff-plan` | `string` | No | This is the backoff plan if the request fails. Defaults to undefined (the request will not be retried).

@default undefined (the request will not be retried) |
| `--members-overrides.server.credential-id` | `string` | No | The credential ID for server authentication |
| `--members-overrides.server.encrypted-paths` | `string[]` | No | This is the paths to encrypt in the request body if credentialId and encryptionPlan are defined. |
| `--members-overrides.server.headers` | `object` | No | These are the headers to include in the request.

Each key-value pair represents a header name and its value.

Note: Specifying an Authorization header here will override the authorization provided by the `credentialId` (if provided). This is an anti-pattern and should be avoided outside of edge case scenarios. |
| `--members-overrides.server.static-ip-addresses-enabled` | `boolean` | No | If enabled, requests will originate from a static set of IPs owned and managed by Vapi.

@default false |
| `--members-overrides.server.timeout-seconds` | `number` | No | This is the timeout in seconds for the request. Defaults to 20 seconds.

@default 20 |
| `--members-overrides.server.url` | `string` | No | This is where the request will be sent. |
| `--members-overrides.server-messages` | `assistant.started | assistant.speechStarted | conversation-update | end-of-call-report | function-call | hang | language-changed | language-change-detected | model-output | phone-call-control | provider.failed | speech-update | status-update | transcript | transcript[transcriptType="final"] | tool-calls | transfer-destination-request | handoff-destination-request | transfer-update | user-interrupted | voice-input | chat.created | chat.deleted | session.created | session.updated | session.deleted | call.deleted | call.delete.failed | call.artifact.upload[]` | No | These are the messages that will be sent to your Server URL. Default is conversation-update,end-of-call-report,function-call,hang,speech-update,status-update,tool-calls,transfer-destination-request,handoff-destination-request,user-interrupted,assistant.started. You can check the shape of the messages in ServerMessage schema. |
| `--members-overrides.start-speaking-plan` | `object` | No | This is the plan for when the assistant should start talking.

You should configure this if you're running into these issues:
- The assistant is too slow to start talking after the customer is done speaking.
- The assistant is too fast to start talking after the customer is done speaking.
- The assistant is so fast that it's actually interrupting the customer. |
| `--members-overrides.start-speaking-plan.custom-endpointing-rules` | `string[]` | No | These are the custom endpointing rules to set an endpointing timeout based on a regex on the customer's speech or the assistant's last message. Customer regexes match speech fragments across a silent keypad entry and exclude the entry itself.

Usage:
- If you have yes/no questions like "are you interested in a loan?", you can set a shorter timeout.
- If you have questions where the customer may pause to look up information like "what's my account number?", you can set a longer timeout.
- If you want to wait longer while customer is enumerating a list of numbers, you can set a longer timeout.

These rules have the highest precedence and will override both `smartEndpointingPlan` and `transcriptionEndpointingPlan` when a rule is matched.

The rules are evaluated in order and the first one that matches will be used.

Order of precedence for endpointing:
1. customEndpointingRules (if any match)
2. smartEndpointingPlan (if set)
3. transcriptionEndpointingPlan

@default [] |
| `--members-overrides.start-speaking-plan.smart-endpointing-enabled` | `string` | No |  |
| `--members-overrides.start-speaking-plan.smart-endpointing-plan` | `string` | No | This is the plan for smart endpointing. Pick between Vapi smart endpointing, LiveKit, or custom endpointing model (or nothing). We strongly recommend using livekit endpointing when working in English. LiveKit endpointing is not supported in other languages, yet.

If this is set, it will override and take precedence over `transcriptionEndpointingPlan`.
This plan will still be overridden by any matching `customEndpointingRules`.

If this is not set, the system will automatically use the transcriber's built-in endpointing capabilities if available. |
| `--members-overrides.start-speaking-plan.transcription-endpointing-plan` | `string` | No | This determines how a customer speech is considered done (endpointing) using the transcription of customer's speech.

Once an endpoint is triggered, the request is sent to `assistant.model`.

Note: This plan is only used if `smartEndpointingPlan` is not set and transcriber does not have built-in endpointing capabilities. If both are provided, `smartEndpointingPlan` takes precedence.
This plan will also be overridden by any matching `customEndpointingRules`. |
| `--members-overrides.start-speaking-plan.wait-seconds` | `number` | No | This is how long assistant waits before speaking. Defaults to 0.4.

This is the minimum it will wait but if there is latency is the pipeline, this minimum will be exceeded. This is intended as a stopgap in case the pipeline is moving too fast.

Example:
- If model generates tokens and voice generates bytes within 100ms, the pipeline still waits 300ms before outputting speech.

Usage:
- If the customer is taking long pauses, set this to a higher value.
- If the assistant is accidentally jumping in too much, set this to a higher value.

@default 0.4 |
| `--members-overrides.stop-speaking-plan` | `object` | No | This is the plan for when assistant should stop talking on customer interruption.

You should configure this if you're running into these issues:
- The assistant is too slow to recognize customer's interruption.
- The assistant is too fast to recognize customer's interruption.
- The assistant is getting interrupted by phrases that are just acknowledgments.
- The assistant is getting interrupted by background noises.
- The assistant is not properly stopping -- it starts talking right after getting interrupted. |
| `--members-overrides.stop-speaking-plan.acknowledgement-phrases` | `string[]` | No | These are the phrases that will never interrupt the assistant, even if numWords threshold is met.
These are typically acknowledgement or backchanneling phrases. |
| `--members-overrides.stop-speaking-plan.backoff-seconds` | `number` | No | This is the seconds to wait before the assistant will start talking again after being interrupted.

Defaults to 1.

@default 1 |
| `--members-overrides.stop-speaking-plan.interruption-phrases` | `string[]` | No | These are the phrases that will always interrupt the assistant immediately, regardless of numWords.
These are typically phrases indicating disagreement or desire to stop. |
| `--members-overrides.stop-speaking-plan.num-words` | `number` | No | This is the number of words that the customer has to say before the assistant will stop talking.

Words like "stop", "actually", "no", etc. will always interrupt immediately regardless of this value.

Words like "okay", "yeah", "right" will never interrupt.

When set to 0, `voiceSeconds` is used in addition to the transcriptions to determine the customer has started speaking.

Defaults to 0.

@default 0 |
| `--members-overrides.stop-speaking-plan.voice-seconds` | `number` | No | This is the seconds customer has to speak before the assistant stops talking. This uses the VAD (Voice Activity Detection) spike to determine if the customer has started speaking.

Considerations:
- A lower value might be more responsive but could potentially pick up non-speech sounds.
- A higher value reduces false positives but might slightly delay the detection of speech onset.

This is only used if `numWords` is set to 0.

Defaults to 0.2

@default 0.2 |
| `--members-overrides.tools:append` | `string[]` | No | Tools to append to the assistant's existing tool configuration. |
| `--members-overrides.transcriber` | `string` | No | These are the options for the assistant's transcriber. |
| `--members-overrides.transport-configurations` | `string[]` | No | These are the configurations to be passed to the transport providers of assistant's calls, like Twilio. You can store multiple configurations for different transport providers. For a call, only the configuration matching the call transport provider is used. |
| `--members-overrides.variable-values` | `object` | No | These are values that will be used to replace the template variables in the assistant messages and other text-based fields.
This uses LiquidJS syntax. https://liquidjs.com/tutorials/intro-to-liquid.html

So for example, `{{ name }}` will be replaced with the value of `name` in `variableValues`.
`{{"now" \| date: "%b %d, %Y, %I:%M %p", "America/New_York"}}` will be replaced with the current date and time in New York.
 Some VAPI reserved defaults:
 - *customer* - the customer object |
| `--members-overrides.voice` | `string` | No | These are the options for the assistant's voice. |
| `--members-overrides.voicemail-detection` | `string` | No | These are the settings to configure or disable voicemail detection. Alternatively, voicemail detection can be configured using the model.tools=[VoicemailTool].
By default, voicemail detection is disabled. |
| `--members-overrides.voicemail-message` | `string` | No | This is the message that the assistant will say if the call is forwarded to voicemail.

If unspecified, it will hang up. |
| `--name` | `string` | No | This is the name of the squad. |

---

### `vapi structured-outputs`

#### `vapi structured-outputs create`

Creates a reusable definition for extracting validated data from conversations using an AI model or regular expression.

`POST /structured-output`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-ids` | `string[]` | No | These are the assistant IDs that this structured output is linked to.

When linked to assistants, this structured output will be available for extraction during those assistant's calls. |
| `--compliance-plan` | `object` | No | Compliance configuration for this output. Only enable overrides if no sensitive data will be stored. |
| `--compliance-plan.force-store-on-hipaa-enabled` | `boolean` | No | Force storage for this output under HIPAA. Only enable if output contains no sensitive data. |
| `--conditions` | `string[]` | No | These are the conditions that gate the execution of this structured output. Every condition must pass for the structured output to run (AND semantics). When omitted or empty, no user-defined conditions gate this output. Send null to clear a previously saved gate. |
| `--description` | `string` | No | This is the description of what the structured output extracts.

Use this to provide context about what data will be extracted and how it will be used. |
| `--model` | `string` | No | This is the model that will be used to extract the structured output.

To provide your own custom system and user prompts for structured output extraction, populate the messages array with your system and user messages. You can specify liquid templating in your system and user messages.
For text extraction, you must reference 'transcript', 'messages', or 'messagesWithConfidence' with the `{{}}` syntax to access the conversation history.
In structured outputs, `{{messages}}` includes conversation text and tool calls/results but omits caller transcription-confidence fields. Text extraction can use `{{messagesWithConfidence}}` when the output needs the original message history with transcription confidence. These variables also apply in structured-output schema descriptions. Audio-targeted (`messages-with-audio`) extraction ignores custom messages. Stored call artifacts and API messages retain their confidence data.
Between the system or user messages, you must reference a variation of the structured output with the `{{}}` syntax to access the structured output definition.
i.e.:
`{{structuredOutput}}`
`{{structuredOutput.name}}`
`{{structuredOutput.description}}`
`{{structuredOutput.schema}}`

If model is not specified, GPT-4.1 will be used by default for extraction, utilizing default system and user prompts.
If messages or required fields are not specified, the default system and user prompts will be used. |
| `--name` | `string` | Yes | This is the name of the structured output. |
| `--regex` | `string` | No | This is the regex pattern to match against the transcript.

Simulation evaluations use a canonical transcript built from recorded messages:
User: and AI: dialogue, AI: tool_calls: JSON name/arguments records, and
AI: tool_call_results: JSON results. System messages are excluded. These
fixed labels apply even when custom artifact transcript labels are configured.
Tool payloads participate in first-match and all-match extraction in event order.
An empty message array falls back to the supplied transcript verbatim.
Production-call extraction and call preview use their existing transcripts,
so previewing the same output on a simulation's call can return a different result.

Only used when type is 'regex'. Supports both raw patterns (e.g. '\d+') and
regex literal format (e.g. '/\d+/gi'). Uses RE2 syntax for safety.

The result depends on the schema type:
- boolean: true if the pattern matches, false otherwise
- string: the first match or first capture group
- number/integer: the first match parsed as a number
- array: all matches |
| `--schema-param` | `object` | No | This is the JSON Schema definition for the structured output.

This is required when creating a structured output. Defines the structure and validation rules for the data that will be extracted. Supports all JSON Schema features including:
- Objects and nested properties
- Arrays and array validation
- String, number, boolean, and null types
- Enums and const values
- Validation constraints (min/max, patterns, etc.)
- Composition with allOf, anyOf, oneOf |
| `--schema.description` | `string` | No | This is the description to help the model understand what it needs to output. |
| `--schema.enum` | `string[]` | No | This array specifies the allowed values that can be used to restrict the output of the model. |
| `--schema.format` | `date-time | time | date | duration | email | hostname | ipv4 | ipv6 | uuid` | No | This is the format of the string. To pass a regex, use the `pattern` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs?api-mode=chat&type-restrictions=string-restrictions |
| `--schema.items` | `object` | No | This is required if the type is "array". This is the schema of the items in the array. This is a recursive reference to JsonSchema. |
| `--schema.items.description` | `string` | No | This is the description to help the model understand what it needs to output. |
| `--schema.items.enum` | `string[]` | No | This array specifies the allowed values that can be used to restrict the output of the model. |
| `--schema.items.format` | `date-time | time | date | duration | email | hostname | ipv4 | ipv6 | uuid` | No | This is the format of the string. To pass a regex, use the `pattern` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs?api-mode=chat&type-restrictions=string-restrictions |
| `--schema.items.items` | `string` | No | This is required if the type is "array". This is the schema of the items in the array. This is a recursive reference to JsonSchema. |
| `--schema.items.pattern` | `string` | No | This is the pattern of the string. This is a regex that will be used to validate the data in question. To use a common format, use the `format` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs#supported-properties |
| `--schema.items.properties` | `object` | No | This is required if the type is "object". This specifies the properties of the object. This is a map of property names to JsonSchema objects. |
| `--schema.items.required` | `string[]` | No | This is a list of properties that are required.

This only makes sense if the type is "object". |
| `--schema.items.title` | `string` | No | This is the title of the schema. |
| `--schema.items.type` | `string | number | integer | boolean | array | object` | No | This is the type of output you'd like.

`string`, `number`, `integer`, `boolean` are the primitive types and should be obvious.

`array` and `object` are more interesting and quite powerful. They allow you to define nested structures.

For `array`, you can define the schema of the items in the array using the `items` property.

For `object`, you can define the properties of the object using the `properties` property. |
| `--schema.pattern` | `string` | No | This is the pattern of the string. This is a regex that will be used to validate the data in question. To use a common format, use the `format` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs#supported-properties |
| `--schema.properties` | `object` | No | This is required if the type is "object". This specifies the properties of the object. This is a map of property names to JsonSchema objects. |
| `--schema.required` | `string[]` | No | This is a list of properties that are required.

This only makes sense if the type is "object". |
| `--schema.title` | `string` | No | This is the title of the schema. |
| `--schema.type` | `string | number | integer | boolean | array | object` | Yes | This is the type of output you'd like.

`string`, `number`, `integer`, `boolean` are the primitive types and should be obvious.

`array` and `object` are more interesting and quite powerful. They allow you to define nested structures.

For `array`, you can define the schema of the items in the array using the `items` property.

For `object`, you can define the properties of the object using the `properties` property. |
| `--type` | `ai | regex` | No | This is the type of structured output.

- 'ai': Uses an LLM to extract structured data from the conversation (default).
- 'regex': Uses a regex pattern to extract data from the transcript without an LLM.

Defaults to 'ai' if not specified. |
| `--workflow-ids` | `string[]` | No | These are the workflow IDs that this structured output is linked to.

When linked to workflows, this structured output will be available for extraction during those workflow's execution. |

#### `vapi structured-outputs delete`

Delete Structured Output

`DELETE /structured-output/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the structured output. |

#### `vapi structured-outputs get`

Returns the structured-output definition identified by its ID.

`GET /structured-output/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the structured output. |

#### `vapi structured-outputs list`

Returns structured-output definitions for the authenticated organization. Filter results by ID, name, or creation and update timestamps.

`GET /structured-output`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | No | This will return structured outputs where the id matches the specified value. |
| `--name` | `string` | No | This will return structured outputs where the name matches the specified value. |
| `--page` | `number` | No | This is the page number to return. Defaults to 1. |
| `--sort-order` | `ASC | DESC` | No | This is the sort order for pagination. Defaults to 'DESC'. |
| `--sort-by` | `createdAt | duration | cost` | No | This is the column to sort by. Defaults to 'createdAt'. |
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi structured-outputs run`

Runs a saved or transient structured-output definition against one or more calls, optionally returning a preview without updating call artifacts.

`POST /structured-output/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--call-ids` | `string[]` | Yes | This is the array of callIds that will be updated with the new structured output value. If preview is true, this array must be provided and contain exactly 1 callId.
If preview is false, up to 100 callIds may be provided. |
| `--preview-enabled` | `boolean` | No | This is the preview flag for the re-run. If true, the re-run will be executed and the response will be returned immediately and the call artifact will NOT be updated.
If false (default), the re-run will be executed and the response will be updated in the call artifact. |
| `--structured-output` | `object` | No | This is the transient structured output that will be run. This must be provided if a structured output ID is not provided.
When the re-run is executed, the structured output value will be added to the existing artifact. |
| `--structured-output.assistant-ids` | `string[]` | No | These are the assistant IDs that this structured output is linked to.

When linked to assistants, this structured output will be available for extraction during those assistant's calls. |
| `--structured-output.compliance-plan` | `object` | No | Compliance configuration for this output. Only enable overrides if no sensitive data will be stored. |
| `--structured-output.compliance-plan.force-store-on-hipaa-enabled` | `boolean` | No | Force storage for this output under HIPAA. Only enable if output contains no sensitive data. |
| `--structured-output.conditions` | `string[]` | No | These are the conditions that gate the execution of this structured output. Every condition must pass for the structured output to run (AND semantics). When omitted or empty, no user-defined conditions gate this output. Send null to clear a previously saved gate. |
| `--structured-output.description` | `string` | No | This is the description of what the structured output extracts.

Use this to provide context about what data will be extracted and how it will be used. |
| `--structured-output.model` | `string` | No | This is the model that will be used to extract the structured output.

To provide your own custom system and user prompts for structured output extraction, populate the messages array with your system and user messages. You can specify liquid templating in your system and user messages.
For text extraction, you must reference 'transcript', 'messages', or 'messagesWithConfidence' with the `{{}}` syntax to access the conversation history.
In structured outputs, `{{messages}}` includes conversation text and tool calls/results but omits caller transcription-confidence fields. Text extraction can use `{{messagesWithConfidence}}` when the output needs the original message history with transcription confidence. These variables also apply in structured-output schema descriptions. Audio-targeted (`messages-with-audio`) extraction ignores custom messages. Stored call artifacts and API messages retain their confidence data.
Between the system or user messages, you must reference a variation of the structured output with the `{{}}` syntax to access the structured output definition.
i.e.:
`{{structuredOutput}}`
`{{structuredOutput.name}}`
`{{structuredOutput.description}}`
`{{structuredOutput.schema}}`

If model is not specified, GPT-4.1 will be used by default for extraction, utilizing default system and user prompts.
If messages or required fields are not specified, the default system and user prompts will be used. |
| `--structured-output.name` | `string` | No | This is the name of the structured output. |
| `--structured-output.regex` | `string` | No | This is the regex pattern to match against the transcript.

Simulation evaluations use a canonical transcript built from recorded messages:
User: and AI: dialogue, AI: tool_calls: JSON name/arguments records, and
AI: tool_call_results: JSON results. System messages are excluded. These
fixed labels apply even when custom artifact transcript labels are configured.
Tool payloads participate in first-match and all-match extraction in event order.
An empty message array falls back to the supplied transcript verbatim.
Production-call extraction and call preview use their existing transcripts,
so previewing the same output on a simulation's call can return a different result.

Only used when type is 'regex'. Supports both raw patterns (e.g. '\d+') and
regex literal format (e.g. '/\d+/gi'). Uses RE2 syntax for safety.

The result depends on the schema type:
- boolean: true if the pattern matches, false otherwise
- string: the first match or first capture group
- number/integer: the first match parsed as a number
- array: all matches |
| `--structured-output.schema` | `object` | No | This is the JSON Schema definition for the structured output.

This is required when creating a structured output. Defines the structure and validation rules for the data that will be extracted. Supports all JSON Schema features including:
- Objects and nested properties
- Arrays and array validation
- String, number, boolean, and null types
- Enums and const values
- Validation constraints (min/max, patterns, etc.)
- Composition with allOf, anyOf, oneOf |
| `--structured-output.schema.description` | `string` | No | This is the description to help the model understand what it needs to output. |
| `--structured-output.schema.enum` | `string[]` | No | This array specifies the allowed values that can be used to restrict the output of the model. |
| `--structured-output.schema.format` | `date-time | time | date | duration | email | hostname | ipv4 | ipv6 | uuid` | No | This is the format of the string. To pass a regex, use the `pattern` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs?api-mode=chat&type-restrictions=string-restrictions |
| `--structured-output.schema.items` | `string` | No | This is required if the type is "array". This is the schema of the items in the array. This is a recursive reference to JsonSchema. |
| `--structured-output.schema.pattern` | `string` | No | This is the pattern of the string. This is a regex that will be used to validate the data in question. To use a common format, use the `format` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs#supported-properties |
| `--structured-output.schema.properties` | `object` | No | This is required if the type is "object". This specifies the properties of the object. This is a map of property names to JsonSchema objects. |
| `--structured-output.schema.required` | `string[]` | No | This is a list of properties that are required.

This only makes sense if the type is "object". |
| `--structured-output.schema.title` | `string` | No | This is the title of the schema. |
| `--structured-output.schema.type` | `string | number | integer | boolean | array | object` | No | This is the type of output you'd like.

`string`, `number`, `integer`, `boolean` are the primitive types and should be obvious.

`array` and `object` are more interesting and quite powerful. They allow you to define nested structures.

For `array`, you can define the schema of the items in the array using the `items` property.

For `object`, you can define the properties of the object using the `properties` property. |
| `--structured-output.type` | `ai | regex` | No | This is the type of structured output.

- 'ai': Uses an LLM to extract structured data from the conversation (default).
- 'regex': Uses a regex pattern to extract data from the transcript without an LLM.

Defaults to 'ai' if not specified. |
| `--structured-output.workflow-ids` | `string[]` | No | These are the workflow IDs that this structured output is linked to.

When linked to workflows, this structured output will be available for extraction during those workflow's execution. |
| `--structured-output-id` | `string` | No | This is the ID of the structured output that will be run. This must be provided unless a transient structured output is provided.
When the re-run is executed, only the value of this structured output will be replaced with the new value, or added if not present. |

#### `vapi structured-outputs update`

Update Structured Output

`PATCH /structured-output/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the structured output. |
| `--schema-override` | `string` | Yes | Set to the string `true` to allow changing the schema's top-level type. Other values do not enable schema type changes. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assistant-ids` | `string[]` | No | These are the assistant IDs that this structured output is linked to.

When linked to assistants, this structured output will be available for extraction during those assistant's calls. |
| `--compliance-plan` | `object` | No | Compliance configuration for this output. Only enable overrides if no sensitive data will be stored. |
| `--compliance-plan.force-store-on-hipaa-enabled` | `boolean` | No | Force storage for this output under HIPAA. Only enable if output contains no sensitive data. |
| `--conditions` | `string[]` | No | These are the conditions that gate the execution of this structured output. Every condition must pass for the structured output to run (AND semantics). When omitted or empty, no user-defined conditions gate this output. Send null to clear a previously saved gate. |
| `--description` | `string` | No | This is the description of what the structured output extracts.

Use this to provide context about what data will be extracted and how it will be used. |
| `--model` | `string` | No | This is the model that will be used to extract the structured output.

To provide your own custom system and user prompts for structured output extraction, populate the messages array with your system and user messages. You can specify liquid templating in your system and user messages.
For text extraction, you must reference 'transcript', 'messages', or 'messagesWithConfidence' with the `{{}}` syntax to access the conversation history.
In structured outputs, `{{messages}}` includes conversation text and tool calls/results but omits caller transcription-confidence fields. Text extraction can use `{{messagesWithConfidence}}` when the output needs the original message history with transcription confidence. These variables also apply in structured-output schema descriptions. Audio-targeted (`messages-with-audio`) extraction ignores custom messages. Stored call artifacts and API messages retain their confidence data.
Between the system or user messages, you must reference a variation of the structured output with the `{{}}` syntax to access the structured output definition.
i.e.:
`{{structuredOutput}}`
`{{structuredOutput.name}}`
`{{structuredOutput.description}}`
`{{structuredOutput.schema}}`

If model is not specified, GPT-4.1 will be used by default for extraction, utilizing default system and user prompts.
If messages or required fields are not specified, the default system and user prompts will be used. |
| `--name` | `string` | No | This is the name of the structured output. |
| `--regex` | `string` | No | This is the regex pattern to match against the transcript.

Simulation evaluations use a canonical transcript built from recorded messages:
User: and AI: dialogue, AI: tool_calls: JSON name/arguments records, and
AI: tool_call_results: JSON results. System messages are excluded. These
fixed labels apply even when custom artifact transcript labels are configured.
Tool payloads participate in first-match and all-match extraction in event order.
An empty message array falls back to the supplied transcript verbatim.
Production-call extraction and call preview use their existing transcripts,
so previewing the same output on a simulation's call can return a different result.

Only used when type is 'regex'. Supports both raw patterns (e.g. '\d+') and
regex literal format (e.g. '/\d+/gi'). Uses RE2 syntax for safety.

The result depends on the schema type:
- boolean: true if the pattern matches, false otherwise
- string: the first match or first capture group
- number/integer: the first match parsed as a number
- array: all matches |
| `--schema-param` | `object` | No | This is the JSON Schema definition for the structured output.

Defines the structure and validation rules for the data that will be extracted. Supports all JSON Schema features including:
- Objects and nested properties
- Arrays and array validation
- String, number, boolean, and null types
- Enums and const values
- Validation constraints (min/max, patterns, etc.)
- Composition with allOf, anyOf, oneOf |
| `--schema.description` | `string` | No | This is the description to help the model understand what it needs to output. |
| `--schema.enum` | `string[]` | No | This array specifies the allowed values that can be used to restrict the output of the model. |
| `--schema.format` | `date-time | time | date | duration | email | hostname | ipv4 | ipv6 | uuid` | No | This is the format of the string. To pass a regex, use the `pattern` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs?api-mode=chat&type-restrictions=string-restrictions |
| `--schema.items` | `object` | No | This is required if the type is "array". This is the schema of the items in the array. This is a recursive reference to JsonSchema. |
| `--schema.items.description` | `string` | No | This is the description to help the model understand what it needs to output. |
| `--schema.items.enum` | `string[]` | No | This array specifies the allowed values that can be used to restrict the output of the model. |
| `--schema.items.format` | `date-time | time | date | duration | email | hostname | ipv4 | ipv6 | uuid` | No | This is the format of the string. To pass a regex, use the `pattern` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs?api-mode=chat&type-restrictions=string-restrictions |
| `--schema.items.items` | `string` | No | This is required if the type is "array". This is the schema of the items in the array. This is a recursive reference to JsonSchema. |
| `--schema.items.pattern` | `string` | No | This is the pattern of the string. This is a regex that will be used to validate the data in question. To use a common format, use the `format` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs#supported-properties |
| `--schema.items.properties` | `object` | No | This is required if the type is "object". This specifies the properties of the object. This is a map of property names to JsonSchema objects. |
| `--schema.items.required` | `string[]` | No | This is a list of properties that are required.

This only makes sense if the type is "object". |
| `--schema.items.title` | `string` | No | This is the title of the schema. |
| `--schema.items.type` | `string | number | integer | boolean | array | object` | No | This is the type of output you'd like.

`string`, `number`, `integer`, `boolean` are the primitive types and should be obvious.

`array` and `object` are more interesting and quite powerful. They allow you to define nested structures.

For `array`, you can define the schema of the items in the array using the `items` property.

For `object`, you can define the properties of the object using the `properties` property. |
| `--schema.pattern` | `string` | No | This is the pattern of the string. This is a regex that will be used to validate the data in question. To use a common format, use the `format` property instead.

OpenAI documentation: https://platform.openai.com/docs/guides/structured-outputs#supported-properties |
| `--schema.properties` | `object` | No | This is required if the type is "object". This specifies the properties of the object. This is a map of property names to JsonSchema objects. |
| `--schema.required` | `string[]` | No | This is a list of properties that are required.

This only makes sense if the type is "object". |
| `--schema.title` | `string` | No | This is the title of the schema. |
| `--schema.type` | `string | number | integer | boolean | array | object` | No | This is the type of output you'd like.

`string`, `number`, `integer`, `boolean` are the primitive types and should be obvious.

`array` and `object` are more interesting and quite powerful. They allow you to define nested structures.

For `array`, you can define the schema of the items in the array using the `items` property.

For `object`, you can define the properties of the object using the `properties` property. |
| `--type` | `ai | regex` | No | This is the type of structured output.

- 'ai': Uses an LLM to extract structured data from the conversation (default).
- 'regex': Uses a regex pattern to extract data from the transcript without an LLM. |
| `--workflow-ids` | `string[]` | No | These are the workflow IDs that this structured output is linked to.

When linked to workflows, this structured output will be available for extraction during those workflow's execution. |

---

### `vapi tools`

#### `vapi tools create`

Creates a reusable tool that assistants can invoke during conversations.

`POST /tool`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `vapi tools delete`

Delete Tool

`DELETE /tool/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the tool. |

#### `vapi tools get`

Get Tool

`GET /tool/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the tool. |

#### `vapi tools list`

Returns reusable tools for the authenticated organization. Filter results by creation or update timestamps and limit the number returned.

`GET /tool`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `number` | No | This is the maximum number of items to return. Defaults to 100. |
| `--created-at-gt` | `string (date-time)` | No | This will return items where the createdAt is greater than the specified value. |
| `--created-at-lt` | `string (date-time)` | No | This will return items where the createdAt is less than the specified value. |
| `--created-at-ge` | `string (date-time)` | No | This will return items where the createdAt is greater than or equal to the specified value. |
| `--created-at-le` | `string (date-time)` | No | This will return items where the createdAt is less than or equal to the specified value. |
| `--updated-at-gt` | `string (date-time)` | No | This will return items where the updatedAt is greater than the specified value. |
| `--updated-at-lt` | `string (date-time)` | No | This will return items where the updatedAt is less than the specified value. |
| `--updated-at-ge` | `string (date-time)` | No | This will return items where the updatedAt is greater than or equal to the specified value. |
| `--updated-at-le` | `string (date-time)` | No | This will return items where the updatedAt is less than or equal to the specified value. |

#### `vapi tools update`

Updates the specified fields of the tool identified by its ID.

`PATCH /tool/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string (uuid)` | Yes | The unique identifier of the tool. |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

---

### `vapi traffic-allocations`

#### `vapi traffic-allocations create`

Creates a new traffic allocation for an assistant, replacing the one currently in effect. To start or adjust a split, send targets naming published versions (such as "v7") with percentages totaling 100; allocationIntent is inferred as 'explicit'. To stop splitting and send every call to the newest published version, send allocationIntent 'follow-latest' with no targets field; stopping always names its intent, so a dropped targets field can never end a split by accident.

`POST /traffic-allocations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--allocation-intent` | `follow-latest | explicit` | No | 'explicit' splits calls across targets, and is inferred when targets is sent. 'follow-latest' sends every call to the newest published version and is how you stop splitting; it must be sent explicitly. |
| `--assistant-id` | `string` | Yes | The assistant whose calls this allocation splits. |
| `--description` | `string` | No | An optional note explaining why you made this change. |
| `--expected-current-allocation-id` | `string (uuid)` | No | Optional concurrency guard. Omit it and the write applies unconditionally (last write wins, matching every other Vapi update surface). Provide the id of the allocation you last read and the write applies only while that allocation is still governing; any mismatch is a 409 carrying the actual current id. |
| `--identity-source` | `object` | No | What identifies a repeat caller under this allocation. Defaults to the caller ID (phone number, or SIP username). Set a 'sip-header' or 'variable' source when your telephony bridges calls so that every call arrives with the same caller ID, which would otherwise send every call to one version. Has no effect while repeatCallerStickiness is false. When omitted, keeps the setting of this assistant's most recent explicit allocation, including after a split was stopped (the caller ID if it has never had one); null is read as omitted. Send type 'caller-id' to reset it. Only valid on explicit allocations. |
| `--identity-source.name` | `string` | No | The SIP header to read, such as "X-Member-Id", or the variable to read, such as "memberId". Required when type is 'sip-header' or 'variable', and not allowed for 'caller-id'. Header names match without regard to case; variable names match exactly. Values are compared with case and whitespace ignored, so "M-42" and "m 42" are one caller, and a withheld-number value such as "anonymous" counts as missing; send a long numeric id as a string. A call where the value is missing or empty is not sticky: it is sent to a version at random, in the proportions of the split. |
| `--identity-source.type` | `caller-id | sip-header | variable` | No | What identifies a caller. 'caller-id' is the caller's phone number, or their SIP username when there is no number. 'sip-header' reads one header of the inbound SIP INVITE, for lines where a contact center or SIP trunk places every call and all calls share one caller ID. A 'sip-header' source applies to inbound phone calls only, and it governs every inbound call to the assistant: one that does not carry the header is never identified by its caller ID instead. It is sent to a version at random each time, and its routing log entry records the miss. Only numbers whose calls arrive over Vapi SIP deliver SIP headers. On a Twilio, Telnyx or Vonage number every inbound call misses, so on an assistant that also answers callers with their own caller IDs, those callers stop staying on one version once a header is named. Outbound and web calls are not affected: an outbound call still stays on one version by the customer it dials. 'variable' reads one of the call's variableValues, such as a member id your integration passes on each call; it is the only source a web call can use, since a web call has no caller ID. A 'variable' source applies to every call, inbound, outbound and web, and a call that does not carry the variable is likewise sent to a version at random with the miss recorded. |
| `--repeat-caller-stickiness` | `boolean` | No | Whether repeat callers stick to one version. When true, callers with a stable identity (phone number or SIP username) always reach the same version within a given split. Set false to draw a fresh random selection for every call, for example when testing a split or when transferred calls share one line. When omitted, keeps the setting of this assistant's most recent explicit allocation, including after a split was stopped (true if it has never had one); null is read as omitted. Send true to reset it. Only valid on explicit allocations. |
| `--targets` | `object[]` | No | The versions to split calls across. Omit to stop splitting (with allocationIntent 'follow-latest'). Order in this array is the selection order (position). |

#### `vapi traffic-allocations get`

Returns a single allocation by id, including its targets and actor attribution.

`GET /traffic-allocations/{id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--id` | `string` | Yes |  |

#### `vapi traffic-allocations get-latest`

The allocation currently in effect for the assistant, with its targets. The response carries no allocation field when traffic splitting has never been configured.

`GET /traffic-allocations/latest`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--assistant-id` | `string` | Yes | The assistant whose latest allocation to return. |

#### `vapi traffic-allocations get-metrics`

Per-assistant-version call metrics over a time window: call counts, configured vs actual traffic share, duration, cost per minute, latency, ended reasons, a bucketed timeseries, and optional structured output aggregations. Calls with no assistant version are reported as an 'unversioned' row.

`GET /traffic-allocations/metrics`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--assistant-id` | `string` | Yes | The assistant whose per-version traffic metrics to return. |
| `--from` | `string (date-time)` | Yes | Start of the metrics window (inclusive), ISO 8601 datetime. |
| `--to` | `string (date-time)` | Yes | End of the metrics window (exclusive), ISO 8601 datetime. Must be later than from, and the window may hold at most 2000 buckets of the requested width. |
| `--bucket` | `hour | day` | No | Bucket size for the timeseries. Defaults to 'day'. |
| `--structured-output-ids` | `string[]` | No | Structured output ids to aggregate per version, as an array or a comma-separated string. At most 5. |

#### `vapi traffic-allocations list`

The append-only history of an assistant's allocations, newest first.

`GET /traffic-allocations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--assistant-id` | `string` | No | Filter to allocations for this assistant. |
| `--page` | `integer` | No | The page number to return. Defaults to 1. |
| `--limit` | `integer` | No | The maximum number of items to return. Defaults to 100. |
| `--sort-order` | `ASC | DESC` | No | The sort order for pagination. Defaults to 'DESC'. |

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--no-extract` | Print the full response body instead of only the part the command returns by default |
| `--no-retry` | Disable automatic retries, including retries on network errors |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

Paginated commands also accept:

| Flag | Description |
|------|-------------|
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `--page-delay <MS>` | Delay between page fetches in milliseconds (default: `100`) |
| `--no-pager` | Disable the pager even on interactive terminals |

Streaming commands also accept:

| Flag | Description |
|------|-------------|
| `--no-stream` | Buffer the streaming response and print it as a single value once complete |
