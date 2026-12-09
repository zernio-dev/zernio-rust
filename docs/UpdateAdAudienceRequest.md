# UpdateAdAudienceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**name** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**spec** | Option<[**models::TargetingSpec**](TargetingSpec.md)> | Full replacement for the stored targeting spec. | [optional]
**url_contains** | Option<[**models::UpdateAdAudienceRequestUrlContains**](UpdateAdAudienceRequestUrlContains.md)> |  | [optional]
**retention_days** | Option<**i32**> | Google Ads website (rule-based) lists only, 1 to 540. How many days a visitor stays in the list. Omit it or send null to keep the window.  An audience read with GET can be sent back as the body: its stored value, sent with name or description, is ignored as before unless it is a new window of a Google website list. | [optional]
**combined_list_rules** | Option<[**Vec<models::UpdateAdAudienceRequestCombinedListRulesInner>**](UpdateAdAudienceRequestCombinedListRulesInner.md)> | Google Ads combined (logical) lists only. The full new set of rules; a person who matches every rule is a member. To take a list out, send the rules without it. | [optional]
**membership_status** | Option<**MembershipStatus**> | Google Ads user lists only. `closed` stops the list from gaining members and from being used for targeting; `open` reopens it. The reversible alternative to a delete. (enum: open, closed) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


