# TrackingSiteInstall

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**method** | Option<**Method**> | How the tag is installed. `snippet` means you paste it; `googletagmanager` means it is published in a Google Tag Manager container. (enum: shopify, wordpress, wix, webflow, googletagmanager, snippet) | [optional]
**store_account_id** | Option<**String**> |  | [optional]
**tag_manager_container** | Option<**String**> | The Google Tag Manager container the tag is published in (`accounts/{id}/containers/{id}`), when installed through Tag Manager. | [optional]
**snippet** | Option<**String**> | The script tag to paste, already pointing at the custom subdomain once it is active. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


