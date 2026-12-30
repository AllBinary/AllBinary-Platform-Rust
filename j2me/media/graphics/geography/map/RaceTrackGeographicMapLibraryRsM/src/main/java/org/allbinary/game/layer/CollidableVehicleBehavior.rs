//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::pickup::PickedUpLayerInterface::PickedUpLayerInterface;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface;
use crate::org::allbinary::game::collision::CollisionType::CollisionType;
use crate::org::allbinary::game::collision::CollisionTypeFactory::CollisionTypeFactory;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::java::lang::Exception::*;
use super::VehiclePropertiesCompositeInterface::VehiclePropertiesCompositeInterface;
use super::CollidableCompositeLayer::CollidableCompositeLayer;
use super::VehicleProperties::VehicleProperties;
use super::VehicleFrictionProperties::VehicleFrictionProperties;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CollidableVehicleBehavior {
    pub base: CollidableDestroyableDamageableBehavior,
    pub totalImpactVelocity: i64,
    pub halfImpactVelocityX: i64,
    pub halfImpactVelocityY: i64,
}

impl crate::org::allbinary::game::collision::CollidableInterface::CollidableInterface for CollidableVehicleBehavior {
    fn isCollidable(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) -> bool { crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehavior::isCollidable(crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn::as_CollidableBaseBehavior_mut(self), p1) }
    fn isCollision(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) -> bool { crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior::isCollision(crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn::as_CollidableDestroyableDamageableBehavior_mut(self), p1, p2) }
    fn collide(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut collidableInterfaceCompositeInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) { Self::collide(self, ownerLayer, collidableInterfaceCompositeInterface) }
    fn getCollisionTypeWith(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<crate::org::allbinary::game::collision::CollisionType::CollisionType>>> { crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehavior::getCollisionTypeWith(crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn::as_CollidableBaseBehavior_mut(self), p1) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for CollidableVehicleBehavior {
    fn getName(&mut self) -> String { crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehavior::getName(crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn::as_CollidableBaseBehavior_mut(self)) }
}

impl CollidableVehicleBehavior {
    

    pub fn new_struct(mut collidable: bool) -> Self {
        let mut this = Self {
            base: CollidableDestroyableDamageableBehavior::new_struct(collidable.clone()),
            totalImpactVelocity: 0_i64,
            halfImpactVelocityX: 0_i64,
            halfImpactVelocityY: 0_i64,
        };
        this.totalImpactVelocity = 0_i64;
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut collidable: bool) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(collidable)))))
    }
    

    // throws Exception
    pub fn collide(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut collidableInterfaceCompositeInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) {
        let mut collisionTypeFactory: Option<Rc<RefCell<CollisionTypeFactory>>> = CollisionTypeFactory::getInstance();
        let mut collisionType: Option<Rc<RefCell<CollisionType>>> = { let java_arguments = (ownerLayer.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>),); crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn::getCollisionTypeWith(jcall!({ let java_arguments = (); crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface::getCollidableInferface(jcall!(collidableInterfaceCompositeInterface)) }), java_arguments.0) };
        if match (&collisionType, &({ let java_field = jcall!(collisionTypeFactory).PICKUP.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = ((ownerLayer).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
            jcall!({ let java_arguments = (); crate::org::allbinary::game::layer::pickup::PickupCompositeInterface::PickupCompositeInterface::getPickupBehavior(jcall!(collidableDestroyableDamageableLayer)) }).doPickupLayer({ let reference = (collidableInterfaceCompositeInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn PickedUpLayerInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) });
        } else if match (&collisionType, &({ let java_field = jcall!(collisionTypeFactory).COLLISION.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (ownerLayer.clone(), collidableInterfaceCompositeInterface.clone(),); self.base.collide(java_arguments.0, java_arguments.1) };
        } else {
            { let java_arguments = (ownerLayer.clone(), { let reference = (collidableInterfaceCompositeInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VehiclePropertiesCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) },); crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn::collideVehicle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        }
    }
    

    pub fn collideInterface(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut collidableInterfaceCompositeInterface: Option<Rc<RefCell<dyn CollidableInterfaceCompositeInterface>>>) {
        ForcedLogUtil::log(String::from("Don't Use Interface Version It Is Slower"), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn collideVehicle(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut vehiclePropertiesCompositeInterface: Option<Rc<RefCell<dyn VehiclePropertiesCompositeInterface>>>) {
        let mut ownerVehicleLayerInterface: Option<Rc<RefCell<dyn VehiclePropertiesCompositeInterface>>> = ({ let reference = (ownerLayer).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VehiclePropertiesCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) });
        let mut ownerVehicleProperties: Option<Rc<RefCell<VehicleProperties>>> = jcall!(ownerVehicleLayerInterface).getVehicleProperties();
        let mut vehicleProperties: Option<Rc<RefCell<VehicleProperties>>> = jcall!(vehiclePropertiesCompositeInterface).getVehicleProperties();
        let mut impactVelocityX: i64 = ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!({ let receiver = jcall!(ownerVehicleProperties).getVelocityProperties(); receiver })) }).getUnscaled(); java_value }) - jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!({ let receiver = jcall!(vehicleProperties).getVelocityProperties(); receiver })) }).getUnscaled();
        let mut impactVelocityY: i64 = ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityYBasicDecimalP(jcall!({ let receiver = jcall!(ownerVehicleProperties).getVelocityProperties(); receiver })) }).getUnscaled(); java_value }) - jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityYBasicDecimalP(jcall!({ let receiver = jcall!(vehicleProperties).getVelocityProperties(); receiver })) }).getUnscaled();
        if impactVelocityX != 0_i64 {
            self.halfImpactVelocityX = (impactVelocityX >> 1);
            jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!({ let receiver = jcall!(ownerVehicleProperties).getVelocityProperties(); receiver })) }).addlong(self.halfImpactVelocityX.clone());
            jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!({ let receiver = jcall!(vehicleProperties).getVelocityProperties(); receiver })) }).addlong(self.halfImpactVelocityX.clone());
        } else {
        }
        if impactVelocityY != 0_i64 {
            self.halfImpactVelocityY = (impactVelocityY >> 1);
            jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityYBasicDecimalP(jcall!({ let receiver = jcall!(ownerVehicleProperties).getVelocityProperties(); receiver })) }).addlong(self.halfImpactVelocityY.clone());
            jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!({ let receiver = jcall!(vehicleProperties).getVelocityProperties(); receiver })) }).addlong(self.halfImpactVelocityY.clone());
        } else {
        }
        { let java_arguments = (ownerVehicleLayerInterface.clone(),); crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn::collideFriction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (vehiclePropertiesCompositeInterface.clone(),); crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn::collideFriction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.totalImpactVelocity = impactVelocityX + impactVelocityY;
    }
    

    pub fn collideFriction(&mut self, mut vehiclePropertiesCompositeInterface: Option<Rc<RefCell<dyn VehiclePropertiesCompositeInterface>>>) {
        let mut vehicleFrictionProperties: Option<Rc<RefCell<VehicleFrictionProperties>>> = jcall!({ let receiver = jcall!(vehiclePropertiesCompositeInterface).getVehicleProperties(); receiver }).getVehicleFrictionProperties();
        jcall!({ let receiver = jcall!({ let receiver = jcall!(vehiclePropertiesCompositeInterface).getVehicleProperties(); receiver }).getVehicleFrictionProperties(); receiver }).friction({ let java_argument = jcall!({ let receiver = jcall!(vehiclePropertiesCompositeInterface).getVehicleProperties(); receiver }).getVelocityProperties(); java_argument }, { let java_argument = jcall!(vehicleFrictionProperties).getCrashFrictionNominator(); java_argument });
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::collision::CollidableInterface::CollidableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableInterface::CollidableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CollidableVehicleBehavior CollidableDestroyableDamageableBehavior CollidableBaseBehavior ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableVehicleBehavior::CollidableVehicleBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableVehicleBehavior CollidableDestroyableDamageableBehavior CollidableBaseBehavior ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableVehicleBehavior CollidableDestroyableDamageableBehavior CollidableBaseBehavior ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CollidableDestroyableDamageableBehavior::default_struct(),
            totalImpactVelocity: 0_i64,
            halfImpactVelocityX: 0_i64,
            halfImpactVelocityY: 0_i64,
        }
    }
}
impl std::ops::Deref for CollidableVehicleBehavior {
    type Target = CollidableDestroyableDamageableBehavior;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CollidableVehicleBehavior {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CollidableVehicleBehaviorDyn: crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn {
    fn as_CollidableVehicleBehavior(&self) -> &CollidableVehicleBehavior;
    fn as_CollidableVehicleBehavior_mut(&mut self) -> &mut CollidableVehicleBehavior;
    fn collideVehicle(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut vehiclePropertiesCompositeInterface: Option<Rc<RefCell<dyn VehiclePropertiesCompositeInterface>>>) { CollidableVehicleBehavior::collideVehicle(self.as_CollidableVehicleBehavior_mut(), ownerLayer, vehiclePropertiesCompositeInterface) }
    fn collideFriction(&mut self, mut vehiclePropertiesCompositeInterface: Option<Rc<RefCell<dyn VehiclePropertiesCompositeInterface>>>) { CollidableVehicleBehavior::collideFriction(self.as_CollidableVehicleBehavior_mut(), vehiclePropertiesCompositeInterface) }
}
impl CollidableVehicleBehaviorDyn for CollidableVehicleBehavior {
    fn as_CollidableVehicleBehavior(&self) -> &CollidableVehicleBehavior { self }
    fn as_CollidableVehicleBehavior_mut(&mut self) -> &mut CollidableVehicleBehavior { self }
}

impl crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn for CollidableVehicleBehavior {
    fn as_CollidableBaseBehavior(&self) -> &crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehavior { &self.base.base }
    fn as_CollidableBaseBehavior_mut(&mut self) -> &mut crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehavior { &mut self.base.base }
    fn collide(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut collidableInterfaceCompositeInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) { Self::collide(self, ownerLayer, collidableInterfaceCompositeInterface) }
    fn isCollision(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) -> bool { crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior::isCollision(crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn::as_CollidableDestroyableDamageableBehavior_mut(self), p1, p2) }
    fn isCollisionInterface(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface>>>) -> bool { crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior::isCollisionInterface(crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn::as_CollidableDestroyableDamageableBehavior_mut(self), p1, p2) }
    fn collideInterface(&mut self, mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut collidableInterfaceCompositeInterface: Option<Rc<RefCell<dyn CollidableInterfaceCompositeInterface>>>) { Self::collideInterface(self, ownerLayer, collidableInterfaceCompositeInterface) }
}
impl crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehaviorDyn for CollidableVehicleBehavior {
    fn as_CollidableDestroyableDamageableBehavior(&self) -> &crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior { &self.base }
    fn as_CollidableDestroyableDamageableBehavior_mut(&mut self) -> &mut crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableBehavior::CollidableDestroyableDamageableBehavior { &mut self.base }
}


