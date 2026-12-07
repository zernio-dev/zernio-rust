# ListPartnershipAdContent200ResponseMediaInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**permalink** | Option<**String**> |  | [optional]
**owner_id** | Option<**String**> |  | [optional]
**has_permission_for_partnership_ad** | Option<**bool**> | True when Meta reports the post as AD_READY or NEEDS_ATTENTION, false for INELIGIBLE or EXCLUDED. Absent when Meta reports no eligibility for the post. | [optional]
**ad_eligibility** | Option<**String**> | Meta's eligibility for the post: AD_READY, NEEDS_ATTENTION, INELIGIBLE or EXCLUDED. | [optional]
**eligibility_errors** | Option<**Vec<String>**> | Why Meta will not run the post, or what needs attention. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


