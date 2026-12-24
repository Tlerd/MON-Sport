use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::admin_views::js_number;
use super::booking_time::is_real_date;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum FinancialPeriod {
    Day,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinancialQuery {
    pub period: FinancialPeriod,
    pub date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FinancialChartPoint {
    pub label: String,
    pub revenue: i64,
    #[serde(serialize_with = "js_number")]
    pub booked_hours: f64,
    pub booking_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FinancialDashboardView {
    pub venue_id: Uuid,
    pub venue_name: String,
    pub period: FinancialPeriod,
    pub date: String,
    pub start_date: String,
    pub end_date: String,
    pub revenue: i64,
    pub total_bookings: i64,
    pub paid_bookings: i64,
    pub unpaid_bookings: i64,
    #[serde(serialize_with = "js_number")]
    pub booked_hours: f64,
    #[serde(serialize_with = "js_number")]
    pub opening_hours: f64,
    #[serde(serialize_with = "js_number")]
    pub occupancy_rate: f64,
    #[serde(serialize_with = "js_number")]
    pub peak_hours: f64,
    #[serde(serialize_with = "js_number")]
    pub normal_hours: f64,
    pub cancelled_bookings: i64,
    pub rejected_bookings: i64,
    #[serde(serialize_with = "js_number")]
    pub cancellation_rate: f64,
    #[serde(serialize_with = "js_number")]
    pub rejection_rate: f64,
    pub total_customers: i64,
    pub returning_customers: i64,
    pub chart_data: Vec<FinancialChartPoint>,
}

pub fn parse_financial_query(pairs: &[(String, String)]) -> Option<FinancialQuery> {
    let mut period: Option<FinancialPeriod> = None;
    let mut date: Option<String> = None;
    for (key, value) in pairs {
        if key == "period" {
            if period.is_some() {
                return None;
            }
            period = Some(match value.as_str() {
                "day" => FinancialPeriod::Day,
                "week" => FinancialPeriod::Week,
                "month" => FinancialPeriod::Month,
                _ => return None,
            });
        } else if key == "date" {
            let in_range = ("2000-01-01"..="2999-12-31").contains(&value.as_str());
            if date.is_some() || !in_range || !is_real_date(value) {
                return None;
            }
            date = Some(value.clone());
        }
    }
    Some(FinancialQuery {
        period: period.unwrap_or(FinancialPeriod::Week),
        date,
    })
}
