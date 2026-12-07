# AmazonSponsoredBrandsCampaignData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_product** | **AdProduct** |  (enum: SPONSORED_BRANDS) | 
**brand_entity_id** | Option<**String**> | The brand (Brand Registry entity) the campaign advertises. Sellers need one. | [optional]
**bid_optimization** | Option<**bool**> | Amazon adjusts placement bids itself. Send false to set placementAdjustments. | [optional][default to true]
**placement_adjustments** | Option<[**Vec<models::AmazonSponsoredBrandsCampaignDataPlacementAdjustmentsInner>**](AmazonSponsoredBrandsCampaignDataPlacementAdjustmentsInner.md)> | Only with bidOptimization false (400 otherwise). | [optional]
**portfolio_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


