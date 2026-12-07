# EventDestination

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Rule ID, used to delete it. | [optional]
**profile_id** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**destination_id** | Option<**String**> | Platform destination (pixel, conversion action, rule, ...). | [optional]
**event_names** | Option<**Vec<String>**> | Event names forwarded to this destination; null forwards every event. | [optional]
**sources** | Option<**Vec<Sources>**> | Event sources forwarded to this destination; null forwards events from every source. (enum: api, relay, hubspot, meta_leads, google_leads, linkedin_leads, tiktok_leads, shopify, woocommerce, stripe, paddle, whop, chargebee, web, salesforce, gohighlevel, postback, form_leads, agentic_order, agent_conversation) | [optional]
**api_secret_verified** | Option<**bool**> | Only when an `apiSecret` was saved by this request. Google Analytics never confirms a Measurement Protocol API secret, so it is `false` there: the first events in GA4 Realtime prove the secret is right. | [optional]
**tracking_tag_problem** | Option<**String**> | Only when the destination needs a tracking tag Zernio could not set up for it (OpenAI Ads sends with the Conversions API key of the account tag, which this request mints for the rule pixel when missing). The rule is saved, but its events fail until the tag exists. | [optional]
**event_name_map** | Option<**std::collections::HashMap<String, String>**> | Renames events for this destination, such as `{ \"Lead\": \"Purchase\" }`; null sends every event under its own name. | [optional]
**value_override** | Option<[**models::ForwardingRuleValueOverride**](ForwardingRuleValueOverride.md)> |  | [optional]
**value_condition** | Option<[**models::ForwardingRuleValueCondition**](ForwardingRuleValueCondition.md)> |  | [optional]
**event_values** | Option<[**std::collections::HashMap<String, models::ForwardingRuleEventValue>**](ForwardingRuleEventValue.md)> | The value this destination gets for each event name, keyed by the name as received (before `eventNameMap` renames it), such as a `Lead` worth 20 EUR and a `QualifiedLead` worth 150 EUR. An event listed here ignores `valueOverride`; events not listed keep it.  The dashboard's Value sent section (Ads, Conversions, a destination) sets this map. | [optional]
**agent_policy** | Option<[**models::ForwardingRuleAgentPolicy**](ForwardingRuleAgentPolicy.md)> |  | [optional]
**agent_event_name** | Option<**String**> | The name a `rename` policy sends agent conversions under, `{event}` standing for the event name; null means `{event}_agent`. | [optional]
**created_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


