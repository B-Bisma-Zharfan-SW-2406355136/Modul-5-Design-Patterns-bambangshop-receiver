use std::fmt::{Display, Formatter, Result};

use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct Notification {
    pub product_title: String,
    pub product_url: String,
    pub product_type: String,
    pub subscriber_name: String,
    pub status: String,
}

impl Display for Notification {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if self.status.to_uppercase().eq("CREATED"){
            return write!(f,
                "Hello {}, let's try our new {} product: {}, only in BambangShop! Check it out here: {}", 
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title, self.product_url)
        } else if self.status.to_uppercase().eq("DELETED"){
            return write!(f,
                "Hello {}, we are sorry to inform you that the {} product: {} already sold out", 
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title)
        } else {
            return write!(f, 
                "Hello {}, lets try our new {} product: {}, grab it out before the stock ran out! Only in BambangShop! Check it out here: {}", 
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title, self.product_url)
        }
    }
}