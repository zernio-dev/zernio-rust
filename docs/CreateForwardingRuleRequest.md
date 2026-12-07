# CreateForwardingRuleRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** |  | 
**account_id** | **String** | Connected ads account ID that owns the destination. | 
**destination_id** | **String** | The platform destination: a pixel, a conversion action, a conversion rule, a GA4 web stream measurement id (`G-…`), a HubSpot portal id, a Salesforce org id, a Mailchimp audience id or a custom endpoint id (`ep_...`). | 
**event_names** | Option<**Vec<String>**> |  | [optional]
**sources** | Option<**Vec<Sources>**> | Forward only events from these sources, such as only `web` for a tracked website. Leave it out to forward events from every source. (enum: api, relay, hubspot, meta_leads, google_leads, linkedin_leads, tiktok_leads, shopify, woocommerce, stripe, paddle, whop, chargebee, web, salesforce, gohighlevel, postback, form_leads, agentic_order, agent_conversation) | [optional]
**event_name_map** | Option<**std::collections::HashMap<String, String>**> | Your event name to the name this destination gets, such as `{ \"Lead\": \"Purchase\" }`. Names not in the map are sent unchanged.  A target spelled like a standard event in another case or form (`purchase`, `generate_lead`) is saved as the standard name (`Purchase`, `Lead`), so each platform gets its own standard event.  `eventNames` and `valueCondition` are checked against the name and value as received, before renaming. The event id is never changed, so deduplication still works. | [optional]
**value_override** | Option<[**models::ForwardingRuleValueOverride**](ForwardingRuleValueOverride.md)> |  | [optional]
**value_condition** | Option<[**models::ForwardingRuleValueCondition**](ForwardingRuleValueCondition.md)> |  | [optional]
**event_values** | Option<[**std::collections::HashMap<String, models::ForwardingRuleEventValue>**](ForwardingRuleEventValue.md)> | The value this destination gets for each event name, keyed by the name as received (before `eventNameMap` renames it), such as a `Lead` worth 20 EUR and a `QualifiedLead` worth 150 EUR. An event listed here ignores `valueOverride`; events not listed keep it.  The dashboard's Value sent section (Ads, Conversions, a destination) sets this map. | [optional]
**agent_policy** | Option<[**models::ForwardingRuleAgentPolicy**](ForwardingRuleAgentPolicy.md)> |  | [optional]
**agent_event_name** | Option<**String**> | The name a `rename` policy sends agent conversions under, `{event}` standing for the event name. Defaults to `{event}_agent`. | [optional]
**api_secret** | Option<**String**> | Google Analytics streams only: the stream's Measurement Protocol API secret (GA4 Admin › Data streams). Optional when the connection has edit access, since Zernio then creates it. Checked against Google's validation server, stored encrypted, never returned. Change it with `PATCH /v1/events/forwarding-rules/{ruleId}`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


