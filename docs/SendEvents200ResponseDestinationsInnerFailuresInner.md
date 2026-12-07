# SendEvents200ResponseDestinationsInnerFailuresInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_index** | Option<**i32**> | Position of the event in the request's `events` array, counted from 0, also when repeats or events this destination does not take were left out. | [optional]
**event_id** | Option<**String**> |  | [optional]
**message** | Option<**String**> |  | [optional]
**code** | Option<[**models::SendConversions200ResponseFailuresInnerCode**](SendConversions200ResponseFailuresInnerCode.md)> |  | [optional]
**field** | Option<**String**> | Google Ads and Campaign Manager 360 only: the event field Google refused (`event_timestamp`, `currency`...), without the `events.events[N].` prefix. Absent when Google named the event but no field. | [optional]
**scope** | Option<**Scope**> | Google Ads and Campaign Manager 360 only, when Google refused the request. Absent for other platforms.  - `event`: Google named this event, and `message` is its own violation. - `batch`: the refusal is about the whole request (destination, account, an outage) and is copied to every event of it. - `batch_rejected`: Google did not name this event, but its resend without the named events failed too. `message` is that resend's error. (enum: event, batch, batch_rejected) | [optional]
**transient** | Option<**bool**> | True when the platform refused the event only for now (busy, down, rate-limited); such an event is queued again when `retryingEventIds` names it. | [optional]
**platform_error** | Option<**std::collections::HashMap<String, serde_json::Value>**> | The platform's own error object, as it sent it (Meta). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


