# SendWhatsAppConversionRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | WhatsApp SocialAccount ID. | 
**event_name** | **EventName** | Event names accepted by Meta's CAPI for Business Messaging. Other standard pixel events including `Lead`, `CompleteRegistration`, `Subscribe`, `Schedule`, `Contact`, `StartTrial`, `AddPaymentInfo`, `Search`, and `SubmitApplication` are rejected with subcode 2804066 (\"Messaging Event Invalid Event Type\") on `action_source = business_messaging` events. Custom event names are also rejected.  Use `LeadSubmitted` (NOT `Lead`) when a lead comes in and `QualifiedLead` once your team qualifies it. `OrderCreated`, `OrderCanceled` and `OrderReturned` track an order placed in the chat; send `value` and `currency` with them (and with `Purchase`) to report the order amount.  (enum: LeadSubmitted, QualifiedLead, Purchase, AddToCart, InitiateCheckout, ViewContent, OrderCreated, OrderCanceled, OrderReturned) | 
**event_time** | Option<**f64**> | Unix seconds. Defaults to the time of the request when omitted. Meta's attribution window is 7 days from click; events older than that lose attribution.  | [optional]
**event_id** | **String** | Stable dedup key. Reuse to suppress duplicate events (Meta dedupes against pixel events with the same id).  | 
**conversation_id** | Option<**String**> | Zernio Conversation `_id` (preferred lookup). The conversation must have a captured `ctwa_clid` in metadata (set automatically by the WhatsApp webhook on the first inbound message after a CTWA ad click), unless `pageId` is sent.  | [optional]
**phone_e164** | Option<**String**> | Contact phone number, digits only with no '+'. When used in lieu of `conversationId`, the handler resolves to the most recent CTWA-attributed conversation for this phone on the supplied account. When `pageId` is sent and no such conversation exists, the event is sent without a click id.  | [optional]
**page_id** | Option<**String**> | Numeric id of the Facebook Page linked to the WABA. Needed when the conversation has no `ctwa_clid`, and sent to Meta only then.  Meta matches on the hashed phone or `email` (one is required, 422 otherwise) and may still not attribute the event. Zernio does not check that the Page is the one linked to the WABA.  | [optional]
**value** | Option<**f64**> | Conversion value (e.g. order total). | [optional]
**currency** | Option<**String**> | ISO 4217 currency code (e.g. `USD`). | [optional]
**content_ids** | Option<**Vec<String>**> | Optional product / content identifiers. | [optional]
**email** | Option<**String**> | User email. Normalized + SHA-256 hashed before sending to Meta. | [optional]
**external_id** | Option<**String**> | Stable customer identifier. Lowercased + SHA-256 hashed before sending to Meta.  | [optional]
**test_code** | Option<**String**> | Meta `test_event_code` passthrough, sent at the request root (a root-level `test_event_code` is accepted as an alias). The event shows in Events Manager's Test Events tab for the dataset whose current test code matches. Meta still processes it like any other event, so remove it in production.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


