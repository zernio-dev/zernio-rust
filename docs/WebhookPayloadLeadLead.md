# WebhookPayloadLeadLead

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Zernio lead ID (AdLead document ID) | 
**platform** | Option<**Platform**> | The ad network the lead came from, or `web` for a tracked website form or a lead sent to POST /v1/leads. (enum: meta, google, linkedin, tiktok, web, ) | [optional]
**leadgen_id** | **String** | The source's lead id: Meta's leadgen_id, the Google, LinkedIn or TikTok form submission id, or for a web lead the tracking hit id or the leadId sent to POST /v1/leads | 
**form_id** | **String** | ID of the form the lead was submitted against: the network's lead form ID, or for a web lead the website form's id (`form` when it has none) or the formId sent to POST /v1/leads (`api` when omitted) | 
**form_name** | Option<**String**> | Human-readable form name (best-effort; may be null) | [optional]
**ad_id** | Option<**String**> | The network's ad ID that drove the lead (null for organic, test and web leads) | [optional]
**adset_id** | Option<**String**> |  | [optional]
**campaign_id** | Option<**String**> |  | [optional]
**fields** | **std::collections::HashMap<String, String>** | Flattened question key -> answer map. For multiple-choice questions the value is the option key (e.g. \"k1\"), not the display label.  | 
**consents** | Option<[**Vec<models::AdLeadConsent>**](AdLeadConsent.md)> | Sent on every delivery since 2026-10-25. Absent when an older event is redelivered, since redeliveries replay the stored payload. | [optional]
**publisher_platform** | Option<**PublisherPlatform**> | Meta leads only: where the lead was submitted, read from the platform field of Meta's lead (`fb` or `ig`). Null for other networks and when Meta does not return it. Absent on redeliveries of events sent before 2026-12-03. (enum: facebook, instagram, ) | [optional]
**is_organic** | **bool** | True when the lead came from an organic post rather than a paid ad | 
**created_at** | **String** | When the lead was submitted, as the source reports it (ISO 8601). For POST /v1/leads, the submittedAt sent, or when Zernio received the lead. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


