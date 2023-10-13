use std::env;
use anyhow::{Error, Result};
use geometry_msgs::msg::Twist as Twist;

fn main() -> Result<(), Error> {
    let context = rclrs::Context::new(env::args())?;

    let node = rclrs::create_node(&context, "unit1_demo")?; 

    let publisher = node.create_publisher::<Twist>("cmd_vel", rclrs::QOS_PROFILE_DEFAULT)?;

    let mut message = Twist::default();

    while context.ok() {
        message.linear.x = 0.2;
        message.angular.z = 0.2;
        println!("Moving velocity lineal x: {} and angular z: {} m/s.",message.linear.x , message.angular.z);
        publisher.publish(&message)?;
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    Ok(())
}