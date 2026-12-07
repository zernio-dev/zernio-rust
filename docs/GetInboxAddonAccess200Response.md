# GetInboxAddonAccess200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**has_access** | **bool** |  | 
**required** | **bool** | The opposite of `hasAccess`: the add-on is needed. | 
**reason** | Option<**Reason**> | Why there is no access. Absent when `hasAccess` is true. (enum: free_plan, appsumo_no_inbox, no_inbox) | [optional]
**can_add_to_subscription** | **bool** | The caller has a paid subscription the add-on can be added to. | 
**is_app_sumo_user** | **bool** |  | 
**app_sumo_tier** | Option<[**models::GetAnalyticsAddonAccess200ResponseAppSumoTier**](GetAnalyticsAddonAccess200ResponseAppSumoTier.md)> |  | 
**trial_available** | **bool** | A free trial of the add-on can still be started. | 
**subscription** | Option<[**models::GetInboxAddonAccess200ResponseSubscription**](GetInboxAddonAccess200ResponseSubscription.md)> |  | [optional]
**plan** | [**models::GetAnalyticsAddonAccess200ResponsePlan**](GetAnalyticsAddonAccess200ResponsePlan.md) |  | 
**inbox** | [**models::GetAnalyticsAddonAccess200ResponseAnalytics**](GetAnalyticsAddonAccess200ResponseAnalytics.md) |  | 
**inherited_from_root_user** | **bool** | Access comes from the team or workspace owner. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


