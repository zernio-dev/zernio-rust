# CreateStandaloneAdRequestImages

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**landscape** | Option<**String**> | Landscape 1.91:1 marketing image URL (e.g. 1200x628). Also accepted via the top-level `imageUrl` for backward compatibility. | [optional]
**square** | Option<**String**> | Square 1:1 marketing image URL (e.g. 1080x1080). Required for Google Display. | [optional]
**logo** | Option<**String**> | Google Search only (ignored on every other campaign type and on Microsoft Ads). The business logo shown with the ads of the new campaign, attached to it after the create as a campaign asset (`field_type` BUSINESS_LOGO) when Google accepts it.  It never fails the create: when it is not attached, the response carries a `business_logo_not_attached:` (or `business_identity_not_attached:`) entry in `warnings` with the reason.  - PNG or JPG, square (1:1), at least 128x128 (1200x1200 recommended), at most 5120 KB. Zernio downloads it first and skips it with a warning when it is not. - Google accepts it only for an account that completed Advertiser verification and has recent Search activity, when it matches the verified business and appears on the landing page. - Only a create that makes the campaign attaches it; with `existingCampaignId` or `adSetId` the existing campaign keeps its own. - The response's `creative.businessLogo` echoes the URL with the Google asset `resourceName`. Read its approval with GET /v1/ads/campaigns/{campaignId}/assets (`businessLogos`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


