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
use crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties;
use crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal;
use crate::org::allbinary::logic::math::vector::AxisMathVectorUtil::AxisMathVectorUtil;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::java::lang::Exception::*;
use super::Movement::Movement;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicConstantVelocityMovement {
    pub base: Movement,
    pub velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>,
    pub speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>,
    pub axisMathVectorUtil: Option<Rc<RefCell<AxisMathVectorUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicConstantVelocityMovement
impl crate::java::lang::JavaCycles::JavaTrace for BasicConstantVelocityMovement {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.velocityProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.speedBasicDecimal, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.axisMathVectorUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.velocityProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.speedBasicDecimal);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.axisMathVectorUtil);
    }
}

impl VelocityInterfaceCompositeInterface for BasicConstantVelocityMovement {
    fn getVelocityProperties(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>> { Self::getVelocityProperties(self) }
}

impl BasicConstantVelocityMovement {
    pub fn advance_layer(&mut self, layer: &mut dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn) {
        let delta1 = jcall!({ let receiver = jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().getVelocityXBasicDecimalP(); receiver }).getScaled();
        let delta2 = jcall!({ let receiver = jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().getVelocityYBasicDecimalP(); receiver }).getScaled();
        let delta3 = jcall!({ let receiver = jcall!(self.velocityProperties).getVelocityZBasicDecimalP(); receiver }).getScaled();
        layer.moveDXYZ(delta1, delta2, delta3);
    }

    

    pub fn new_struct(mut basicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(basicDecimal, velocityProperties);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut basicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>) {
        let this: &mut Self = self;
    this.base = Movement::new_struct();
        this.speedBasicDecimal = crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal_ZERO_BIGDECIMAL.with(Clone::clone).clone();
        this.axisMathVectorUtil = AxisMathVectorUtil::getInstance();
        { let java_arguments = (basicDecimal.clone(),); crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn::setSpeedBasicDecimal(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.velocityProperties = velocityProperties.clone();
    }

    pub fn new(mut basicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(basicDecimal, velocityProperties);
        this
    }
    

    pub fn init(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: i32, mut otherAngle: i32) {
        self.speedBasicDecimal = speedBasicDecimal.clone();
        let mut angleFactory: Option<Rc<RefCell<AngleFactory>>> = AngleFactory::getInstance();
        { let java_receiver = self.velocityProperties.clone(); let java_arguments = (speedBasicDecimal.clone(), { let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((angleFactory).clone(), angle.clone()); java_argument }, { let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((angleFactory).clone(), otherAngle.clone()); java_argument },); jcall!(java_receiver).as_BasicVelocityProperties_mut().setVelocityWithBigDecimal(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn moveOutsideRadius(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut radius: i64, mut angle: i32, mut otherAngle: i32) {
        let mut scaleFactorValue: i32 = jcall!(self.speedBasicDecimal).getScaledFactorValue();
        let mut xVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateX(radius.clone(), angle.clone()) / ((scaleFactorValue) as i64))) as i32);
        let mut yVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateY(radius.clone(), angle.clone()) / ((scaleFactorValue) as i64))) as i32);
        let mut zVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateZ(radius.clone(), otherAngle.clone()) / ((scaleFactorValue) as i64))) as i32);
        jcall!(layer).moveDXYZ(xVector.clone(), yVector.clone(), zVector.clone());
    }
    

    // throws Exception
    pub fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) {
        { let java_receiver = layer.clone(); let java_arguments = ({ let java_argument = jcall!({ let receiver = jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().getVelocityXBasicDecimalP(); receiver }).getScaled(); java_argument }, { let java_argument = jcall!({ let receiver = jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().getVelocityYBasicDecimalP(); receiver }).getScaled(); java_argument }, { let java_argument = jcall!({ let receiver = jcall!(self.velocityProperties).getVelocityZBasicDecimalP(); receiver }).getScaled(); java_argument },); jcall!(java_receiver).moveDXYZ(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn toString(&mut self) -> String {
        return jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().toString();
    }
    

    pub fn stop(&mut self) {
        jcall!(self.velocityProperties).as_BasicVelocityProperties_mut().zero();
    }
    

    pub fn getVelocityProperties(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>> {
        return self.velocityProperties.clone();
    }
    

    pub fn setVelocityProperties(&mut self, mut velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>) {
        self.velocityProperties = velocityProperties.clone();
    }
    

    pub fn setSpeedBasicDecimal(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.speedBasicDecimal = speedBasicDecimal.clone();
    }
    

    pub fn getSpeedBasicDecimal(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> {
        return self.speedBasicDecimal.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn VelocityInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn VelocityInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicConstantVelocityMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::BasicConstantVelocityMovement::BasicConstantVelocityMovementDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicConstantVelocityMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Movement::default_struct(),
            velocityProperties: None,
            speedBasicDecimal: None,
            axisMathVectorUtil: None,
        }
    }
}
impl std::ops::Deref for BasicConstantVelocityMovement {
    type Target = Movement;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicConstantVelocityMovement {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BasicConstantVelocityMovementDyn: crate::org::allbinary::physics::movement::Movement::MovementDyn + crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface {
    fn as_BasicConstantVelocityMovement(&self) -> &BasicConstantVelocityMovement;
    fn as_BasicConstantVelocityMovement_mut(&mut self) -> &mut BasicConstantVelocityMovement;
    fn moveOutsideRadius(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut radius: i64, mut angle: i32, mut otherAngle: i32) { BasicConstantVelocityMovement::moveOutsideRadius(self.as_BasicConstantVelocityMovement_mut(), layer, radius, angle, otherAngle) }
    fn setVelocityProperties(&mut self, mut velocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>) { BasicConstantVelocityMovement::setVelocityProperties(self.as_BasicConstantVelocityMovement_mut(), velocityProperties) }
    fn setSpeedBasicDecimal(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>) { BasicConstantVelocityMovement::setSpeedBasicDecimal(self.as_BasicConstantVelocityMovement_mut(), speedBasicDecimal) }
    fn getSpeedBasicDecimal(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> { BasicConstantVelocityMovement::getSpeedBasicDecimal(self.as_BasicConstantVelocityMovement_mut()) }
}
impl BasicConstantVelocityMovementDyn for BasicConstantVelocityMovement {
    fn as_BasicConstantVelocityMovement(&self) -> &BasicConstantVelocityMovement { self }
    fn as_BasicConstantVelocityMovement_mut(&mut self) -> &mut BasicConstantVelocityMovement { self }
}

impl crate::org::allbinary::physics::movement::Movement::MovementDyn for BasicConstantVelocityMovement {
    fn as_Movement(&self) -> &crate::org::allbinary::physics::movement::Movement::Movement { &self.base }
    fn as_Movement_mut(&mut self) -> &mut crate::org::allbinary::physics::movement::Movement::Movement { &mut self.base }
}
impl crate::org::allbinary::physics::movement::MovementInterface::MovementInterface for BasicConstantVelocityMovement {
    fn init(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: i32, mut otherAngle: i32) { Self::init(self, speedBasicDecimal, angle, otherAngle) }
    fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) { Self::process(self, layer) }
    fn stop(&mut self) { Self::stop(self) }
}


