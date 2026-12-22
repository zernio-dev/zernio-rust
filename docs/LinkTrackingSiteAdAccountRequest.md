# LinkTrackingSiteAdAccountRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** |  | 
**account_id** | **String** | The connected ad platform account (`accountId` from the ad accounts list). | 
**ad_account_id** | Option<**String**> | `adAccountId` from the ad accounts list (null where it is null there). | 
**destination_id** | Option<**String**> | One of the ad account's `destinations`. | [optional]
**new_destination** | Option<**bool**> | Create a new purchase destination on the ad account instead of using one. | [optional]
**replace_rule_id** | Option<**String**> | A rule of this account to replace once the new one is written. | [optional]
**event_names** | Option<**Vec<String>**> | Event names to forward; null or left out forwards every event. | [optional]
**sources** | Option<**Vec<Sources>**> | Event sources to forward; null or left out forwards every source. (enum: api, relay, hubspot, meta_leads, google_leads, linkedin_leads, tiktok_leads, shopify, woocommerce, stripe, paddle, whop, chargebee, web, salesforce, gohighlevel, postback, form_leads, agentic_order, agent_conversation) | [optional]
**site_ids** | Option<**Vec<String>**> | Tracking sites of the profile whose events to forward; null or left out forwards every website. | [optional]
**web_event_names** | Option<**Vec<String>**> | Page events from the website forwarded besides conversions, such as `PageView`. Left out keeps the rule's current ones (or the replaced rule's); null forwards none. | [optional]
**event_values** | Option<[**std::collections::HashMap<String, models::ForwardingRuleEventValue>**](ForwardingRuleEventValue.md)> | The value this destination gets for each event name, keyed by the name as received (before `eventNameMap` renames it), such as a `Lead` worth 20 EUR and a `QualifiedLead` worth 150 EUR. An event listed here ignores `valueOverride`; events not listed keep it.  The dashboard's Value sent section (Ads, Conversions, a destination) sets this map. | [optional]
**excluded_user_fields** | Option<**Vec<ExcludedUserFields>**> | The event's `user` fields this destination never gets, such as `email`. The event is stored, and sent to other rules, with them.  Fewer fields mean fewer matches, and a platform refuses an event left with nothing it can match. Click ids, the page URL, and fields you put in `platformData` are sent as they are. (enum: email, phone, externalId, firstName, lastName, city, state, zip, country, dob, gender, companyName, title, ipAddress, userAgent) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


