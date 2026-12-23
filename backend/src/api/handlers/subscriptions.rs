use actix_web::{web, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::AuthenticatedUser;
use crate::error::AppError;
use crate::models::subscription::{
    BillingInterval, CreateSubscriptionRequest, Plan, PlanResponse, Subscription,
    SubscriptionResponse, SubscriptionStatus, UpdateSubscriptionRequest,
};

const PLAN_COLUMNS: &str = "id, name, description, price, billing_interval, features, workflow_limit, execution_limit, storage_limit, is_active, created_at, updated_at";
const SUBSCRIPTION_COLUMNS: &str = "id, user_id, plan_id, status, current_period_start, current_period_end, cancel_at_period_end, payment_provider, payment_provider_id, created_at, updated_at";

fn period_end(interval: BillingInterval, start: DateTime<Utc>) -> DateTime<Utc> {
    match interval {
        BillingInterval::Monthly => start + Duration::days(30),
        BillingInterval::Yearly => start + Duration::days(365),
    }
}

pub async fn get_plans(
    _auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, AppError> {
    let plans = sqlx::query_as::<_, Plan>(&format!(
        "SELECT {PLAN_COLUMNS} FROM plans WHERE is_active = TRUE ORDER BY price ASC, name ASC"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    let response: Vec<PlanResponse> = plans.into_iter().map(PlanResponse::from).collect();
    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_subscription(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, AppError> {
    let subscription = fetch_latest_subscription(pool.get_ref(), auth.user_id).await?;
    let Some(subscription) = subscription else {
        return Err(AppError::NotFound("No subscription found".to_string()));
    };
    let plan = fetch_plan(pool.get_ref(), subscription.plan_id).await?;
    Ok(HttpResponse::Ok().json(SubscriptionResponse::from_subscription(
        subscription,
        plan,
    )))
}

pub async fn create_subscription(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    payload: web::Json<CreateSubscriptionRequest>,
) -> Result<HttpResponse, AppError> {
    let plan = fetch_plan(pool.get_ref(), payload.plan_id).await?;
    if !plan.is_active {
        return Err(AppError::BadRequest(
            "Selected plan is not available".to_string(),
        ));
    }

    if let Some(existing) = fetch_latest_subscription(pool.get_ref(), auth.user_id).await? {
        if matches!(
            existing.status,
            SubscriptionStatus::Active | SubscriptionStatus::PastDue | SubscriptionStatus::Trialing
        ) {
            return Err(AppError::Conflict(
                "User already has an active subscription".to_string(),
            ));
        }
    }

    let now = Utc::now();
    let current_period_end = period_end(plan.billing_interval, now);
    let subscription = sqlx::query_as::<_, Subscription>(&format!(
        r#"
        INSERT INTO subscriptions (
            user_id, plan_id, status, current_period_start, current_period_end,
            cancel_at_period_end, payment_provider, payment_provider_id
        )
        VALUES ($1, $2, 'active', $3, $4, false, NULL, $5)
        RETURNING {SUBSCRIPTION_COLUMNS}
        "#
    ))
    .bind(auth.user_id)
    .bind(plan.id)
    .bind(now)
    .bind(current_period_end)
    .bind(&payload.payment_method_id)
    .fetch_one(pool.get_ref())
    .await?;

    Ok(HttpResponse::Created().json(
        SubscriptionResponse::from_subscription(subscription, plan),
    ))
}

pub async fn update_subscription(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    payload: web::Json<UpdateSubscriptionRequest>,
) -> Result<HttpResponse, AppError> {
    let current = fetch_latest_subscription(pool.get_ref(), auth.user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("No subscription found".to_string()))?;

    let now = Utc::now();
    let (plan_id, period_start, period_end_value) = match payload.plan_id {
        Some(new_plan_id) if new_plan_id != current.plan_id => {
            let plan = fetch_plan(pool.get_ref(), new_plan_id).await?;
            if !plan.is_active {
                return Err(AppError::BadRequest(
                    "Selected plan is not available".to_string(),
                ));
            }
            (
                new_plan_id,
                now,
                period_end(plan.billing_interval, now),
            )
        }
        Some(_) => (
            current.plan_id,
            current.current_period_start,
            current.current_period_end,
        ),
        None => (
            current.plan_id,
            current.current_period_start,
            current.current_period_end,
        ),
    };
    let cancel_at_period_end = payload
        .cancel_at_period_end
        .unwrap_or(current.cancel_at_period_end);

    let subscription = sqlx::query_as::<_, Subscription>(&format!(
        r#"
        UPDATE subscriptions
        SET plan_id = $1,
            current_period_start = $2,
            current_period_end = $3,
            cancel_at_period_end = $4,
            updated_at = NOW()
        WHERE id = $5
        RETURNING {SUBSCRIPTION_COLUMNS}
        "#
    ))
    .bind(plan_id)
    .bind(period_start)
    .bind(period_end_value)
    .bind(cancel_at_period_end)
    .bind(current.id)
    .fetch_one(pool.get_ref())
    .await?;

    let plan = fetch_plan(pool.get_ref(), subscription.plan_id).await?;
    Ok(HttpResponse::Ok().json(SubscriptionResponse::from_subscription(
        subscription,
        plan,
    )))
}

async fn fetch_plan(pool: &PgPool, plan_id: Uuid) -> Result<Plan, AppError> {
    sqlx::query_as::<_, Plan>(&format!(
        "SELECT {PLAN_COLUMNS} FROM plans WHERE id = $1"
    ))
    .bind(plan_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Plan not found".to_string()))
}

async fn fetch_latest_subscription(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Subscription>, AppError> {
    Ok(sqlx::query_as::<_, Subscription>(&format!(
        "SELECT {SUBSCRIPTION_COLUMNS} FROM subscriptions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1"
    ))
    .bind(user_id)
    .fetch_optional(pool)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn billing_period_matches_interval() {
        let start = Utc::now();
        assert_eq!(
            period_end(BillingInterval::Monthly, start),
            start + Duration::days(30)
        );
        assert_eq!(
            period_end(BillingInterval::Yearly, start),
            start + Duration::days(365)
        );
    }
}
