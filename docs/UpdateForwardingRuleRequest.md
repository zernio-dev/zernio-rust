# UpdateForwardingRuleRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_secret** | Option<**String**> |  | [optional]
**event_name_map** | Option<**std::collections::HashMap<String, String>**> | Your event name to the name this destination gets, such as `{ \"Lead\": \"Purchase\" }`. Names not in the map are sent unchanged.  A target spelled like a standard event in another case or form (`purchase`, `generate_lead`) is saved as the standard name (`Purchase`, `Lead`), so each platform gets its own standard event.  `eventNames` and `valueCondition` are checked against the name and value as received, before renaming. The event id is never changed, so deduplication still works. | [optional]
**value_override** | Option<[**models::ForwardingRuleValueOverride**](ForwardingRuleValueOverride.md)> |  | [optional]
**value_condition** | Option<[**models::ForwardingRuleValueCondition**](ForwardingRuleValueCondition.md)> |  | [optional]
**event_values** | Option<[**std::collections::HashMap<String, models::ForwardingRuleEventValue>**](ForwardingRuleEventValue.md)> | The value this destination gets for each event name, keyed by the name as received (before `eventNameMap` renames it), such as a `Lead` worth 20 EUR and a `QualifiedLead` worth 150 EUR. An event listed here ignores `valueOverride`; events not listed keep it.  The dashboard's Value sent section (Ads, Conversions, a destination) sets this map. | [optional]
**agent_policy** | Option<[**models::ForwardingRuleAgentPolicy**](ForwardingRuleAgentPolicy.md)> |  | [optional]
**agent_event_name** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


