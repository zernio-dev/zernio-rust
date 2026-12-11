# LinkedInLeadForm

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | [**models::UpdateAdSetRequestRegionalRegulationIdentitiesValue**](UpdateAdSetRequestRegionalRegulationIdentitiesValue.md) |  | 
**owner** | [**models::LinkedInLeadFormOwner**](LinkedInLeadFormOwner.md) |  | 
**name** | **String** |  | 
**state** | **String** | One of DRAFT, PUBLISHED or ARCHIVED. | 
**version_tag** | Option<**String**> |  | [optional]
**creation_locale** | Option<[**models::LinkedInLeadFormPlatformDataLocale**](LinkedInLeadFormPlatformDataLocale.md)> |  | [optional]
**content** | Option<**serde_json::Value**> | The form's questions, legal disclaimer and post-submission page, in LinkedIn's shape. | [optional]
**hidden_fields** | Option<**Vec<serde_json::Value>**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


