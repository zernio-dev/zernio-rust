# ListTrackingSiteAdAccounts200ResponseAdAccountsInnerRulesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The forwarding rule id. | 
**destination_id** | **String** |  | 
**event_names** | Option<**Vec<String>**> | Null forwards every event. | 
**sources** | Option<**Vec<String>**> | Null forwards events from every source. | 
**site_ids** | Option<**Vec<String>**> | Null forwards events from every website of the profile. | 
**event_values** | Option<[**std::collections::HashMap<String, models::ForwardingRuleEventValue>**](ForwardingRuleEventValue.md)> | The value this destination gets for each event name, keyed by the name as received (before `eventNameMap` renames it), such as a `Lead` worth 20 EUR and a `QualifiedLead` worth 150 EUR. An event listed here ignores `valueOverride`; events not listed keep it.  The dashboard's Value sent section (Ads, Conversions, a destination) sets this map. | 
**excluded_user_fields** | Option<**Vec<ExcludedUserFields>**> | The event's `user` fields this destination never gets, such as `email`. The event is stored, and sent to other rules, with them.  Fewer fields mean fewer matches, and a platform refuses an event left with nothing it can match. Click ids, the page URL, and fields you put in `platformData` are sent as they are. (enum: email, phone, externalId, firstName, lastName, city, state, zip, country, dob, gender, companyName, title, ipAddress, userAgent) | [optional]
**event_name_map** | Option<**std::collections::HashMap<String, String>**> | Renames: the event name as received, mapped to the name the destination gets. Null renames nothing. | [optional]
**value_condition** | Option<[**models::ForwardingRuleValueCondition**](ForwardingRuleValueCondition.md)> |  | [optional]
**value_override** | Option<[**models::ForwardingRuleValueOverride**](ForwardingRuleValueOverride.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


