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
// package org.allbinary.physics.movement
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer;
use crate::org::allbinary::game::physics::acceleration::GravityUtil::GravityUtil;
use crate::org::allbinary::game::physics::velocity::VelocityProperties::VelocityProperties;
use crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal;
use crate::java::lang::Exception::*;
use super::BasicConstantVelocityMovement::BasicConstantVelocityMovement;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicGravityConstantVelocityMovement {
    pub base: BasicConstantVelocityMovement,
    pub gravityUtil: Option<Rc<RefCell<GravityUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicGravityConstantVelocityMovement
impl crate::java::lang::JavaCycles::JavaTrace for BasicGravityConstantVelocityMovement {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gravityUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gravityUtil);
    }
}


impl BasicGravityConstantVelocityMovement {
    

    pub fn new_struct(mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(speedBasicDecimal);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        let this: &mut Self = self;
    this.base.init_struct(speedBasicDecimal.clone(), { let java_argument = VelocityProperties::new({ let java_argument = ((jcall!(speedBasicDecimal).getUnscaled()) as i32); java_argument }, { let java_argument = ((jcall!(speedBasicDecimal).getUnscaled()) as i32); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>); java_argument });
        this.gravityUtil = GravityUtil::getInstance();
        // super(...) is in the struct literal above
    }

    pub fn new(mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(speedBasicDecimal);
        this
    }
    

    // throws Exception
    pub fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) {
        { let java_arguments = (layer.clone(),); self.base.process(java_arguments.0) };
        { let java_receiver = self.gravityUtil.clone(); let java_arguments = ({ let java_argument = self.getVelocityProperties(); java_argument }, ({ let java_field = jcall!(self.gravityUtil).GAME_GRAVITY_VELOCITY.clone(); java_field }).clone(),); jcall!(java_receiver).process(java_arguments.0, java_arguments.1); };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicGravityConstantVelocityMovement BasicConstantVelocityMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicGravityConstantVelocityMovement BasicConstantVelocityMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " BasicGravityConstantVelocityMovement BasicConstantVelocityMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicConstantVelocityMovement::default_struct(),
            gravityUtil: None,
        }
    }
}
impl std::ops::Deref for BasicGravityConstantVelocityMovement {
    type Target = BasicConstantVelocityMovement;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicGravityConstantVelocityMovement {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn for BasicGravityConstantVelocityMovement {
    fn as_BasicConstantVelocityMovement(&self) -> &crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovement { &self.base }
    fn as_BasicConstantVelocityMovement_mut(&mut self) -> &mut crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovement { &mut self.base }
}
impl crate::org::allbinary::physics::movement::Movement::MovementDyn for BasicGravityConstantVelocityMovement {
    fn as_Movement(&self) -> &crate::org::allbinary::physics::movement::Movement::Movement { &self.base.base }
    fn as_Movement_mut(&mut self) -> &mut crate::org::allbinary::physics::movement::Movement::Movement { &mut self.base.base }
}
impl crate::org::allbinary::physics::movement::MovementInterface::MovementInterface for BasicGravityConstantVelocityMovement {
    fn init(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>>, p2: i32, p3: i32) { crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovement::init(crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn::as_BasicConstantVelocityMovement_mut(self), p1, p2, p3) }
    fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) { Self::process(self, layer) }
    fn stop(&mut self) { crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovement::stop(crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn::as_BasicConstantVelocityMovement_mut(self)) }
}
impl crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface for BasicGravityConstantVelocityMovement {
    fn getVelocityProperties(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>> { crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovement::getVelocityProperties(crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn::as_BasicConstantVelocityMovement_mut(self)) }
}


