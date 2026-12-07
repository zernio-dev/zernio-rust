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

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


