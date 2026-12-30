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
// package org.allbinary.game.physics.velocity
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::direction::DirectionUtil::DirectionUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal;
use crate::org::allbinary::logic::math::vector::AxisMathVectorUtil::AxisMathVectorUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::PositionStrings::PositionStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::BasicVelocityInterface::BasicVelocityInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicVelocityProperties {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub velocityXBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>,
    pub velocityYBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>,
    pub velocityZBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>,
    pub axisMathVectorUtil: Option<Rc<RefCell<AxisMathVectorUtil>>>,
    pub directionUtil: Option<Rc<RefCell<DirectionUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicVelocityProperties
impl crate::java::lang::JavaCycles::JavaTrace for BasicVelocityProperties {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.velocityXBasicDecimal, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.velocityYBasicDecimal, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.velocityZBasicDecimal, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.axisMathVectorUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.directionUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.velocityXBasicDecimal);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.velocityYBasicDecimal);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.velocityZBasicDecimal);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.axisMathVectorUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.directionUtil);
    }
}

impl BasicVelocityInterface for BasicVelocityProperties {
    fn getVelocityXBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> { Self::getVelocityXBasicDecimalP(self) }
    fn getVelocityYBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> { Self::getVelocityYBasicDecimalP(self) }
    fn zero(&mut self) { Self::zero(self) }
    fn setVelocityWithBigDecimalAndDirection(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) { Self::setVelocityWithBigDecimalAndDirection(self, magnitudeBasicDecimal, direction, otherDirection) }
    fn addVelocityWithBigDecimalAndDirection(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) { Self::addVelocityWithBigDecimalAndDirection(self, magnitudeBasicDecimal, direction, otherDirection) }
    fn setVelocityWithDirection(&mut self, mut magnitude: i64, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) { Self::setVelocityWithDirection(self, magnitude, direction, otherDirection) }
    fn addVelocityWithDirection(&mut self, mut magnitude: i64, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) { Self::addVelocityWithDirection(self, magnitude, direction, otherDirection) }
    fn setVelocityWithBigDecimal(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setVelocityWithBigDecimal(self, magnitudeBasicDecimal, angle, otherAngle) }
    fn addVelocityWithBigDecimal(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::addVelocityWithBigDecimal(self, magnitudeBasicDecimal, angle, otherAngle) }
    fn setVelocity(&mut self, mut magnitude: i64, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::setVelocity(self, magnitude, angle, otherAngle) }
    fn addVelocity(&mut self, mut magnitude: i64, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { Self::addVelocity(self, magnitude, angle, otherAngle) }
    fn addVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) { Self::addVelocityi(self, magnitude, angle, otherAngle) }
}

impl BasicVelocityProperties {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            velocityXBasicDecimal: None,
            velocityYBasicDecimal: None,
            velocityZBasicDecimal: None,
            axisMathVectorUtil: None,
            directionUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.axisMathVectorUtil = AxisMathVectorUtil::getInstance();
        this.directionUtil = DirectionUtil::getInstance();
        this.velocityXBasicDecimal = BasicDecimal::new(0_i64.clone());
        this.velocityYBasicDecimal = BasicDecimal::new(0_i64.clone());
        this.velocityZBasicDecimal = BasicDecimal::new(0_i64.clone());
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn zero(&mut self) {
        jcall!(self.velocityXBasicDecimal).setint(0);
        jcall!(self.velocityYBasicDecimal).setint(0);
        jcall!(self.velocityZBasicDecimal).setint(0);
    }
    

    pub fn getVelocityXBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> {
        return self.velocityXBasicDecimal.clone();
    }
    

    pub fn getVelocityYBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> {
        return self.velocityYBasicDecimal.clone();
    }
    

    pub fn getVelocityZBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> {
        return self.velocityZBasicDecimal.clone();
    }
    

    pub fn setVelocityWithBigDecimalAndDirection(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(direction.clone());
        let mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(otherDirection.clone());
        { let java_arguments = (magnitudeBasicDecimal.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::setVelocityWithBigDecimal(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn setVelocityWithDirection(&mut self, mut magnitude: i64, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(direction.clone());
        let mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(otherDirection.clone());
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::setVelocity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn addVelocityWithBigDecimalAndDirection(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(direction.clone());
        let mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(otherDirection.clone());
        { let java_arguments = (magnitudeBasicDecimal.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::addVelocityWithBigDecimal(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn addVelocityWithDirection(&mut self, mut magnitude: i64, mut direction: Option<Rc<RefCell<Direction>>>, mut otherDirection: Option<Rc<RefCell<Direction>>>) {
        let mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(direction.clone());
        let mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> = jcall!(self.directionUtil).getAngle(otherDirection.clone());
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::addVelocity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn setVelocityWithBigDecimal(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        let mut magnitude: i64 = jcall!(magnitudeBasicDecimal).getUnscaled();
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::setVelocity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn addVelocityWithBigDecimal(&mut self, mut magnitudeBasicDecimal: Option<Rc<RefCell<BasicDecimal>>>, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        let mut magnitude: i64 = jcall!(magnitudeBasicDecimal).getUnscaled();
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::addVelocity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn setVelocity(&mut self, mut magnitude: i64, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = (magnitude.clone(), { let java_argument = ((jcall!(angle).getValue()) as i32); java_argument }, ((jcall!(otherAngle).getValue()) as i32),); crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::setVelocityi(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn addVelocity(&mut self, mut magnitude: i64, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, mut otherAngle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        { let java_arguments = (magnitude.clone(), { let java_argument = ((jcall!(angle).getValue()) as i32); java_argument }, ((jcall!(otherAngle).getValue()) as i32),); <dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>::addVelocityi(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn setVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) {
        let mut xVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateX(magnitude.clone(), angle.clone()); java_value }) / ((jcall!(self.velocityXBasicDecimal).getScaledFactorValue()) as i64));
        let mut yVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateY(magnitude.clone(), angle.clone()); java_value }) / ((jcall!(self.velocityYBasicDecimal).getScaledFactorValue()) as i64));
        let mut zVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateZ(magnitude.clone(), otherAngle.clone()); java_value }) / ((jcall!(self.velocityZBasicDecimal).getScaledFactorValue()) as i64));
        jcall!(self.velocityXBasicDecimal).setlong(xVector.clone());
        jcall!(self.velocityYBasicDecimal).setlong(yVector.clone());
        jcall!(self.velocityZBasicDecimal).setlong(zVector.clone());
    }
    

    pub fn addVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) {
        let mut xVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateX(magnitude.clone(), angle.clone()); java_value }) / ((jcall!(self.velocityXBasicDecimal).getScaledFactorValue()) as i64));
        let mut yVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateY(magnitude.clone(), angle.clone()); java_value }) / ((jcall!(self.velocityYBasicDecimal).getScaledFactorValue()) as i64));
        let mut zVector: i64 = (({ let java_value = jcall!(self.axisMathVectorUtil).calculateZ(magnitude.clone(), otherAngle.clone()); java_value }) / ((jcall!(self.velocityZBasicDecimal).getScaledFactorValue()) as i64));
        jcall!(self.velocityXBasicDecimal).addlong(xVector.clone());
        jcall!(self.velocityYBasicDecimal).addlong(yVector.clone());
        jcall!(self.velocityZBasicDecimal).addlong(zVector.clone());
    }
    

    pub fn toString(&mut self) -> String {
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut positionStrings: Option<Rc<RefCell<PositionStrings>>> = PositionStrings::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        jcall!(stringBuffer).append(String::from("Velocity "));
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).X_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(self.velocityXBasicDecimal.clone())); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Y_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(self.velocityYBasicDecimal.clone())); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Z_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(self.velocityZBasicDecimal.clone())); java_argument });
        return jcall!(stringBuffer).toString();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            velocityXBasicDecimal: None,
            velocityYBasicDecimal: None,
            velocityZBasicDecimal: None,
            axisMathVectorUtil: None,
            directionUtil: None,
        }
    }
}
pub trait BasicVelocityPropertiesDyn: std::any::Any + crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface {
    fn as_BasicVelocityProperties(&self) -> &BasicVelocityProperties;
    fn as_BasicVelocityProperties_mut(&mut self) -> &mut BasicVelocityProperties;
    fn getVelocityZBasicDecimalP(&mut self) -> Option<Rc<RefCell<BasicDecimal>>> { BasicVelocityProperties::getVelocityZBasicDecimalP(self.as_BasicVelocityProperties_mut()) }
    fn setVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) { BasicVelocityProperties::setVelocityi(self.as_BasicVelocityProperties_mut(), magnitude, angle, otherAngle) }
}
impl BasicVelocityPropertiesDyn for BasicVelocityProperties {
    fn as_BasicVelocityProperties(&self) -> &BasicVelocityProperties { self }
    fn as_BasicVelocityProperties_mut(&mut self) -> &mut BasicVelocityProperties { self }
}


