# ListCampaignAssets200ResponseBusinessLogosInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**primary_status** | Option<**String**> | Serving state of the campaign link (`campaign_asset.primary_status`): ELIGIBLE, LIMITED, NOT_ELIGIBLE, PENDING, PAUSED, REMOVED or UNKNOWN. | [optional]
**primary_status_reasons** | Option<**Vec<String>**> | Why it is not serving at full capacity (`campaign_asset.primary_status_reasons`): ASSET_UNDER_REVIEW, ASSET_DISAPPROVED, ASSET_APPROVED_LABELED, ASSET_LINK_PAUSED or ASSET_LINK_REMOVED. | [optional]
**approval_status** | Option<**String**> | Policy approval of the asset (`asset.policy_summary.approval_status`): APPROVED, APPROVED_LIMITED, AREA_OF_INTEREST_ONLY, DISAPPROVED or UNKNOWN. | [optional]
**review_status** | Option<**String**> | Policy review progress (`asset.policy_summary.review_status`): REVIEW_IN_PROGRESS, REVIEWED, UNDER_APPEAL, ELIGIBLE_MAY_SERVE or UNKNOWN. | [optional]
**asset_resource_name** | Option<**String**> |  | [optional]
**campaign_asset_resource_name** | Option<**String**> |  | [optional]
**image_url** | Option<**String**> | Google-hosted copy of the logo. | [optional]
**width** | Option<**i32**> |  | [optional]
**height** | Option<**i32**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


