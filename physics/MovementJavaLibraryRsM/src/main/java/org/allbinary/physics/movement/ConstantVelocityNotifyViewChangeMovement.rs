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

pub struct ConstantVelocityNotifyViewChangeMovement {
    pub base: Movement,
    pub basicVelocityProperties: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>,
    pub speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>,
    pub axisMathVectorUtil: Option<Rc<RefCell<AxisMathVectorUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ConstantVelocityNotifyViewChangeMovement
impl crate::java::lang::JavaCycles::JavaTrace for ConstantVelocityNotifyViewChangeMovement {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicVelocityProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.speedBasicDecimal, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.axisMathVectorUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicVelocityProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.speedBasicDecimal);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.axisMathVectorUtil);
    }
}


impl ConstantVelocityNotifyViewChangeMovement {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Movement::new_struct(),
            basicVelocityProperties: None,
            speedBasicDecimal: None,
            axisMathVectorUtil: None,
        };
        this.axisMathVectorUtil = AxisMathVectorUtil::getInstance();
        this.speedBasicDecimal = { let java_value = (crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal_ZERO_BIGDECIMAL.with(Clone::clone)).clone(); java_value }.clone();
        this.basicVelocityProperties = BasicVelocityProperties::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: i32, mut otherAngle: i32) {
        self.speedBasicDecimal = speedBasicDecimal.clone();
        let mut angleFactory: Option<Rc<RefCell<AngleFactory>>> = AngleFactory::getInstance();
        { let java_arguments = (speedBasicDecimal.clone(), { let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((angleFactory).clone(), angle.clone()); java_argument }, { let java_argument = crate::org::allbinary::math::AngleFactory::AngleFactory::getAtOnReference((angleFactory).clone(), otherAngle.clone()); java_argument },); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::setVelocityWithBigDecimal(jcall!(self.basicVelocityProperties), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn moveOutsideRadius(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut radius: i64, mut angle: i32, mut otherAngle: i32) {
        let mut scaleFactorValue: i32 = jcall!(self.speedBasicDecimal).getScaledFactorValue();
        let mut xVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateX(radius.clone(), angle.clone()) / ((scaleFactorValue) as i64))) as i32);
        let mut yVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateY(radius.clone(), angle.clone()) / ((scaleFactorValue) as i64))) as i32);
        let mut zVector: i32 = (((jcall!(self.axisMathVectorUtil).calculateZ(radius.clone(), otherAngle.clone()) / ((scaleFactorValue) as i64))) as i32);
        { let java_arguments = (xVector.clone(), yVector.clone(), zVector.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::moveDXYZ(jcall!(layer), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    // throws Exception
    pub fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) {
        let mut x: i32 = jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityXBasicDecimalP(jcall!(self.basicVelocityProperties)) }).getScaled();
        let mut y: i32 = jcall!({ let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::getVelocityYBasicDecimalP(jcall!(self.basicVelocityProperties)) }).getScaled();
        let mut z: i32 = jcall!({ let receiver = jcall!(self.basicVelocityProperties).getVelocityZBasicDecimalP(); receiver }).getScaled();
        { let java_arguments = (x.clone(), y.clone(), z.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::moveDXYZ(jcall!(layer), java_arguments.0, java_arguments.1, java_arguments.2) };
        if x != 0 || y != 0 || z != 0 {
            jcall!(layer).onViewPositionChangeEvent();
        }
    }
    

    pub fn stop(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface::zero(jcall!(self.basicVelocityProperties)) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::MovementInterface::MovementInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ConstantVelocityNotifyViewChangeMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ConstantVelocityNotifyViewChangeMovement Movement ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::physics::movement::Movement::MovementDyn>>));
        }
        this
    }
}
impl std::ops::Deref for ConstantVelocityNotifyViewChangeMovement {
    type Target = Movement;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ConstantVelocityNotifyViewChangeMovement {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::physics::movement::Movement::MovementDyn for ConstantVelocityNotifyViewChangeMovement {
    fn as_Movement(&self) -> &crate::org::allbinary::physics::movement::Movement::Movement { &self.base }
    fn as_Movement_mut(&mut self) -> &mut crate::org::allbinary::physics::movement::Movement::Movement { &mut self.base }
}
impl crate::org::allbinary::physics::movement::MovementInterface::MovementInterface for ConstantVelocityNotifyViewChangeMovement {
    fn init(&mut self, mut speedBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: i32, mut otherAngle: i32) { Self::init(self, speedBasicDecimal, angle, otherAngle) }
    fn process(&mut self, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>>) { Self::process(self, layer) }
    fn stop(&mut self) { Self::stop(self) }
}


