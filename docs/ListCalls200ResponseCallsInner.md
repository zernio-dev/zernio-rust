# ListCalls200ResponseCallsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**_id** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> | Owning account. The unified /v1/calls/{id} detail + recording endpoints work for any channel; the channel-specific endpoints remain for account-scoped access. | [optional]
**conversation_id** | Option<**String**> | Inbox conversation with the counterparty, when one exists. | [optional]
**contact_id** | Option<**String**> | CRM Contact for the counterparty, when resolved. | [optional]
**channel** | Option<**Channel**> |  (enum: whatsapp, pstn) | [optional]
**direction** | Option<**Direction**> |  (enum: inbound, outbound) | [optional]
**from** | Option<**String**> | Caller number (E.164). | [optional]
**to** | Option<**String**> | Callee number (E.164). | [optional]
**forward_to** | Option<**String**> | Destination the call was routed to (tel:/sip:/wss:), snapshotted at routing time. | [optional]
**greeting** | Option<**String**> | Outbound PSTN only. Message spoken to the callee on answer. | [optional]
**status** | Option<**Status**> |  (enum: ringing, answered, ended, failed) | [optional]
**is_voicemail** | Option<**bool**> | True when an inbound call went to voicemail. | [optional]
**amd** | Option<**bool**> | Outbound answering-machine detection was requested for this call. | [optional]
**answered_machine** | Option<**bool**> | With `amd`, whether a machine (vs a human) answered. | [optional]
**forward_caller_id** | Option<**ForwardCallerId**> | Caller ID presented on the forwarded leg. (enum: business, caller) | [optional]
**recording_enabled** | Option<**bool**> | Effective flag for THIS call (number default + per-call override, resolved at create time). | [optional]
**transcription_enabled** | Option<**bool**> |  | [optional]
**transcription_language** | Option<**TranscriptionLanguage**> |  (enum: auto, en, es) | [optional]
**started_at** | Option<**String**> |  | [optional]
**answered_at** | Option<**String**> | Outbound calls: when the person answered. With `amd`, when the detection result arrived, so it is later than the pickup, and null if the call ended first. Always null on inbound calls. | [optional]
**bridge_started_at** | Option<**String**> | When Zernio started connecting the two sides, after any greeting or recording notice. Null if the call ended before that, and on inbound WhatsApp calls without a notice. It can be set on a call whose connection failed, whose forward destination did not pick up, or that went to voicemail.  Outbound calls without a greeting or notice: set once the connection request succeeds, null if it fails. Browser calls: when the person answered, or when the greeting or notice ended; null if the call ended before that. | [optional]
**transfer_started_at** | Option<**String**> | Internal marker, not a transfer you asked for (that is `transferredAt`). Outbound calls: the same moment as `answeredAt`, or when your browser joined on a browser call. Inbound calls: set only when one of several ringing browsers picks up. Use `bridgeStartedAt` for when the bridge started. | [optional]
**ended_at** | Option<**String**> |  | [optional]
**transferred_at** | Option<**String**> | When the call was blind-transferred (POST /v1/voice/calls/{id}/transfer). | [optional]
**duration_seconds** | Option<**i32**> |  | [optional]
**end_reason** | Option<**EndReason**> | Why the call ended. `rejected`: the other party declined or was busy. `meta_rejected`: WhatsApp refused to place an outbound WhatsApp call before the person was rung, usually because they have not allowed calls from your business or the number cannot take business calls. (enum: hangup, no_answer, rejected, meta_rejected, error) | [optional]
**hangup_cause** | Option<**String**> | The specific reason the call ended, such as normal_clearing, not_found or time_limit. Use it when endReason is too general. | [optional]
**sip_hangup_cause** | Option<**String**> | SIP response code that ended the call, when SIP-signalled (e.g. '403', '488'). The real failure reason for SIP legs. | [optional]
**call_errors** | Option<[**Vec<models::CallRecordCallErrorsInner>**](CallRecordCallErrorsInner.md)> | Per-call failure log (dial failed, bridge failed, recording error). | [optional]
**recording_url** | Option<**String**> | May be expired. Resolve a fresh playable URL via GET /v1/calls/{id}/recording (any channel). | [optional]
**last_transcript_snippet** | Option<**String**> | Most recent transcript segment, for list previews. | [optional]
**content_not_retained** | Option<**bool**> | True when this team does not retain content and the call asked for a recording, a transcript or a voicemail. Use the `call.transcript_segment` and `call.recording_ready` webhooks. | [optional]
**transcript** | Option<[**Vec<models::CallRecordTranscriptInner>**](CallRecordTranscriptInner.md)> | Full transcript segments (detail endpoint only; omitted from lists). | [optional]
**billing** | Option<[**models::CallRecordBilling**](CallRecordBilling.md)> |  | [optional]
**created_at** | Option<**String**> |  | [optional]
**updated_at** | Option<**String**> |  | [optional]
**contact_name** | Option<**String**> | CRM contact name for the counterparty, when resolved. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


