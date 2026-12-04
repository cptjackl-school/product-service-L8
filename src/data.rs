use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Contoso Wireless Gaming Mouse".to_string(),
            price: 49.99,
            description: "A lightweight wireless gaming mouse with responsive optical tracking, programmable buttons, and customizable RGB lighting.".to_string(),
            image: "/catnip.jpg".to_string()
        },
        Product {
            id: 2,
            name: "Salty Sailor Portable Bluetooth Speaker".to_string(),
            price: 79.99,
            description: "A compact waterproof Bluetooth speaker with rich stereo sound, deep bass, and up to 12 hours of battery life.".to_string(),
            image: "/squid.jpg".to_string()
        },
        Product {
            id: 3,
            name: "Mermaid True Wireless Earbuds".to_string(),
            price: 99.99,
            description: "Comfortable true wireless earbuds with active noise cancellation, touch controls, and a charging case for all-day listening.".to_string(),
            image: "/mermaid.jpg".to_string()
        },
        Product {
            id: 4,
            name: "Ocean Explorer Smartwatch".to_string(),
            price: 199.99,
            description: "A fitness-focused smartwatch with heart-rate tracking, sleep monitoring, GPS, notifications, and a bright always-on display.".to_string(),
            image: "/ocean.jpg".to_string()
        },
        Product {
            id: 5,
            name: "Pirate Parrot 1080p Webcam".to_string(),
            price: 69.99,
            description: "A high-definition USB webcam with autofocus, dual microphones, and a privacy cover for clear calls and livestreaming.".to_string(),
            image: "/pirate.jpg".to_string()
        },
        Product {
            id: 6,
            name: "Seafarer's Mechanical Keyboard".to_string(),
            price: 129.99,
            description: "A full-size mechanical gaming keyboard with tactile switches, customizable backlighting, and a detachable wrist rest.".to_string(),
            image: "/tug.jpg".to_string()
        },
        Product {
            id: 7,
            name: "Seashell Portable Monitor".to_string(),
            price: 249.99,
            description: "A slim 24-inch Full HD portable monitor with USB-C connectivity, an adjustable stand, and built-in speakers.".to_string(),
            image: "/bed.jpg".to_string()
        },
        Product {
            id: 8,
            name: "Nautical 65W USB-C Charger".to_string(),
            price: 39.99,
            description: "A compact three-port GaN charger that delivers fast, efficient power to laptops, tablets, and smartphones.".to_string(),
            image: "/knot.jpg".to_string()
        },
        Product {
            id: 9,
            name: "Contoso Claw Wireless Controller".to_string(),
            price: 59.99,
            description: "An ergonomic wireless controller with textured grips, responsive triggers, programmable rear buttons, and vibration feedback.".to_string(),
            image: "/crabby.jpg".to_string()
        },
        Product {
            id: 10,
            name: "Ahoy Smart Home Hub".to_string(),
            price: 149.99,
            description: "A voice-enabled smart home hub that controls compatible lights, thermostats, speakers, and other connected devices.".to_string(),
            image: "/lifejacket.jpg".to_string()
        }
    ]
}