use laravel::auth::{Authenticatable, RememberToken, UserProvider};
use laravel::container::singleton;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::permissions::Role;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// 收銀機 4 位數 PIN 的雜湊；`None` 代表尚未設定。
    #[serde(skip)]
    pub pin: Option<PasswordHash>,
    /// 每次重設 PIN 或停用就加一，讓先前以 PIN 登入的工作階段失效。
    #[serde(skip)]
    #[default]
    pub pin_version: i64,
    #[serde(skip)]
    pub deactivated_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// 設計稿規定收銀員與店長可用 PIN，老闆只用帳號密碼。
    pub fn can_use_pin(&self) -> bool {
        self.deactivated_at.is_none() && matches!(Role::parse(&self.role), Some(Role::Cashier | Role::Manager))
    }
}

/// 只找得到在職員工：停用後既不能登入，既有工作階段也在下一次請求失效。
#[singleton]
pub struct ActiveUsers;

impl UserProvider for ActiveUsers {
    type User = User;

    async fn find(&self, id: &u64) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::id.eq(*id) & User::deactivated_at.is_null())
            .first()
            .await
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::email.eq(login) & User::deactivated_at.is_null())
            .first()
            .await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let mut user = user.clone();
        update!(user {
            password: password.clone()
        })
        .await
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let id = user.id;
        laravel::db::query!("UPDATE users SET remember_token = {token} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            role: "cashier",
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
