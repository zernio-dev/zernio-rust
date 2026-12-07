# SendConversions200ResponseFailuresInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_index** | Option<**i32**> | Index into the submitted events array. | [optional]
**event_id** | Option<**String**> | Echoes back the eventId of the failed event. | [optional]
**message** | Option<**String**> |  | [optional]
**code** | Option<[**models::SendConversions200ResponseFailuresInnerCode**](SendConversions200ResponseFailuresInnerCode.md)> |  | [optional]
**field** | Option<**String**> | Google Ads and Campaign Manager 360 only: the event field Google refused (`event_timestamp`, `currency`...), without the `events.events[N].` prefix. Absent when Google named the event but no field. | [optional]
**scope** | Option<**Scope**> | Google Ads and Campaign Manager 360 only, when Google refused the request. Absent for other platforms.  - `event`: Google named this event, and `message` is its own violation. - `batch`: the refusal is about the whole request (destination, account, an outage) and is copied to every event of it. - `batch_rejected`: Google did not name this event, but its resend without the named events failed too. `message` is that resend's error. (enum: event, batch, batch_rejected) | [optional]
**platform_error** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Meta only. Meta's own error for the rejected chunk, with credentials redacted: `message`, `type`, `code`, `error_subcode`, `error_user_title`, `error_user_msg` and `fbtrace_id` when Meta sends them. `message` above already ends with `error_user_msg`. Absent when Meta returned no error body.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


