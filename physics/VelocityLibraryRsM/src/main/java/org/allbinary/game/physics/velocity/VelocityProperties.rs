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
use super::BasicVelocityProperties::BasicVelocityProperties;
use super::VelocityInterface::VelocityInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VelocityProperties {
    pub base: BasicVelocityProperties,
    pub maxForwardVelocity: i32,
    pub maxReverseVelocity: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VelocityProperties
impl crate::java::lang::JavaCycles::JavaTrace for VelocityProperties {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static VelocityProperties_NULL_VELOCITY_PROPERTIES: crate::JavaStatic<Option<Rc<RefCell<VelocityProperties>>>> = crate::JavaStatic::new(|| VelocityProperties::new(0, 0));
impl VelocityInterface for VelocityProperties {
    fn getMaxForwardVelocity(&mut self) -> i32 { Self::getMaxForwardVelocity(self) }
    fn getMaxReverseVelocity(&mut self) -> i32 { Self::getMaxReverseVelocity(self) }
    fn limitMaxXYForwardVelocity(&mut self) { Self::limitMaxXYForwardVelocity(self) }
    fn limitMaxXYReverseVelocity(&mut self) { Self::limitMaxXYReverseVelocity(self) }
    fn limitXYToForwardAndReverseMaxVelocity(&mut self) { Self::limitXYToForwardAndReverseMaxVelocity(self) }
    fn limitMaxXYVelocity(&mut self, mut maxVelocity: i32) { Self::limitMaxXYVelocity(self, maxVelocity) }
    fn setMaxForwardVelocity(&mut self, mut maxForwardVelocity: i32) { Self::setMaxForwardVelocity(self, maxForwardVelocity) }
    fn setMaxReverseVelocity(&mut self, mut maxReverseVelocity: i32) { Self::setMaxReverseVelocity(self, maxReverseVelocity) }
}
impl crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface for VelocityProperties {
    fn getVelocityXBasicDecimalP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>> { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::getVelocityXBasicDecimalP(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self)) }
    fn getVelocityYBasicDecimalP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>> { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::getVelocityYBasicDecimalP(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self)) }
    fn zero(&mut self) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::zero(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self)) }
    fn setVelocityWithBigDecimalAndDirection(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>>, p2: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>, p3: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::setVelocityWithBigDecimalAndDirection(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn addVelocityWithBigDecimalAndDirection(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>>, p2: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>, p3: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::addVelocityWithBigDecimalAndDirection(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn setVelocityWithDirection(&mut self, p1: i64, p2: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>, p3: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::setVelocityWithDirection(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn addVelocityWithDirection(&mut self, p1: i64, p2: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>, p3: Option<Rc<RefCell<crate::org::allbinary::direction::Direction::Direction>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::addVelocityWithDirection(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn setVelocityWithBigDecimal(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, p3: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::setVelocityWithBigDecimal(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn addVelocityWithBigDecimal(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::logic::math::BasicDecimal::BasicDecimal>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, p3: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::addVelocityWithBigDecimal(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn setVelocity(&mut self, p1: i64, p2: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, p3: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::setVelocity(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn addVelocity(&mut self, p1: i64, p2: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>, p3: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) { crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties::addVelocity(crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn::as_BasicVelocityProperties_mut(self), p1, p2, p3) }
    fn addVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) { Self::addVelocityi(self, magnitude, angle, otherAngle) }
}

impl VelocityProperties {
    

    pub fn new_struct(mut maxForwardVelocity: i32, mut maxReverseVelocity: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(maxForwardVelocity, maxReverseVelocity);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut maxForwardVelocity: i32, mut maxReverseVelocity: i32) {
        let this: &mut Self = self;
    this.base = BasicVelocityProperties::new_struct();
        { let java_arguments = (maxForwardVelocity.clone(),); this.setMaxForwardVelocity(java_arguments.0) };
        { let java_arguments = (maxReverseVelocity.clone(),); this.setMaxReverseVelocity(java_arguments.0) };
    }

    pub fn new(mut maxForwardVelocity: i32, mut maxReverseVelocity: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(maxForwardVelocity, maxReverseVelocity);
        this
    }
    

    pub fn getMaxForwardVelocity(&mut self) -> i32 {
        return self.maxForwardVelocity.clone();
    }
    

    pub fn setMaxForwardVelocity(&mut self, mut maxForwardVelocity: i32) {
        self.maxForwardVelocity = maxForwardVelocity.clone();
    }
    

    pub fn getMaxReverseVelocity(&mut self) -> i32 {
        return self.maxReverseVelocity.clone();
    }
    

    pub fn setMaxReverseVelocity(&mut self, mut maxReverseVelocity: i32) {
        self.maxReverseVelocity = maxReverseVelocity.clone();
    }
    

    pub fn limitMaxXYForwardVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxForwardVelocity(); java_argument },); self.limitMaxXYVelocity(java_arguments.0) };
    }
    

    pub fn limitMaxXYReverseVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxReverseVelocity(); java_argument },); self.limitMaxXYVelocity(java_arguments.0) };
    }
    

    pub fn limitMaxYForwardVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxForwardVelocity(); java_argument },); self.limitMaxYVelocity(java_arguments.0) };
    }
    

    pub fn limitMaxYReverseVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxReverseVelocity(); java_argument },); self.limitMaxYVelocity(java_arguments.0) };
    }
    

    pub fn limitMaxXForwardVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxForwardVelocity(); java_argument },); self.limitMaxXVelocity(java_arguments.0) };
    }
    

    pub fn limitMaxXReverseVelocity(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxReverseVelocity(); java_argument },); self.limitMaxXVelocity(java_arguments.0) };
    }
    

    pub fn isOverXYMaxForwardVelocity(&mut self) -> bool {
        return { let java_arguments = ({ let java_argument = self.getMaxForwardVelocity(); java_argument },); self.isOverXYMaxVelocity(java_arguments.0) };
    }
    

    pub fn isOverXYMaxReverseVelocity(&mut self) -> bool {
        return { let java_arguments = ({ let java_argument = self.getMaxReverseVelocity(); java_argument },); self.isOverXYMaxVelocity(java_arguments.0) };
    }
    

    pub fn limitXYToForwardAndReverseMaxVelocity(&mut self) {
        self.limitMaxXYForwardVelocity();
        self.limitMaxXYReverseVelocity();
    }
    

    pub fn limitMaxXYVelocity(&mut self, mut maxVelocity: i32) {
        self.limitMaxXVelocity(maxVelocity.clone());
        self.limitMaxYVelocity(maxVelocity.clone());
    }
    

    pub fn limitMaxPositiveYVelocity(&mut self, mut maxVelocity: i32) {
        if jcall!(self.velocityYBasicDecimal).getUnscaled() > ((maxVelocity) as i64) {
            jcall!(self.velocityYBasicDecimal).setint(maxVelocity.clone());
        }
    }
    

    pub fn limitMaxNegativeYVelocity(&mut self, mut maxVelocity: i32) {
        if jcall!(self.velocityYBasicDecimal).getUnscaled() < ((-maxVelocity) as i64) {
            jcall!(self.velocityYBasicDecimal).setint(-maxVelocity);
        }
    }
    

    pub fn limitMaxYVelocity(&mut self, mut maxVelocity: i32) {
        self.limitMaxPositiveYVelocity(maxVelocity.clone());
        self.limitMaxNegativeYVelocity(maxVelocity.clone());
    }
    

    pub fn limitMaxXVelocity(&mut self, mut maxVelocity: i32) {
        if jcall!(self.velocityXBasicDecimal).getUnscaled() > ((maxVelocity) as i64) {
            jcall!(self.velocityXBasicDecimal).setint(maxVelocity.clone());
        }
        if jcall!(self.velocityXBasicDecimal).getUnscaled() < ((-maxVelocity) as i64) {
            jcall!(self.velocityXBasicDecimal).setint(-maxVelocity);
        }
    }
    

    pub fn isOverXYMaxVelocity(&mut self, mut maxVelocity: i32) -> bool {
        if jcall!(self.velocityXBasicDecimal).getUnscaled() > ((maxVelocity) as i64) {
            return true;
        }
        if jcall!(self.velocityXBasicDecimal).getUnscaled() < ((-maxVelocity) as i64) {
            return true;
        }
        if jcall!(self.velocityYBasicDecimal).getUnscaled() > ((maxVelocity) as i64) {
            return true;
        }
        if jcall!(self.velocityYBasicDecimal).getUnscaled() < ((-maxVelocity) as i64) {
            return true;
        }
        return false;
    }
    

    pub fn setVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) {
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); self.base.setVelocityi(java_arguments.0, java_arguments.1, java_arguments.2) };
        self.limitXYToForwardAndReverseMaxVelocity();
    }
    

    pub fn addVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) {
        { let java_arguments = (magnitude.clone(), angle.clone(), otherAngle.clone(),); self.base.addVelocityi(java_arguments.0, java_arguments.1, java_arguments.2) };
        self.limitXYToForwardAndReverseMaxVelocity();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn VelocityInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn VelocityInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityInterface::BasicVelocityInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::VelocityInterface::VelocityInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VelocityProperties BasicVelocityProperties ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " VelocityProperties BasicVelocityProperties ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicVelocityProperties::default_struct(),
            maxForwardVelocity: 0,
            maxReverseVelocity: 0,
        }
    }
}
impl std::ops::Deref for VelocityProperties {
    type Target = BasicVelocityProperties;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for VelocityProperties {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn for VelocityProperties {
    fn as_BasicVelocityProperties(&self) -> &crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties { &self.base }
    fn as_BasicVelocityProperties_mut(&mut self) -> &mut crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties { &mut self.base }
    fn setVelocityi(&mut self, mut magnitude: i64, mut angle: i32, mut otherAngle: i32) { Self::setVelocityi(self, magnitude, angle, otherAngle) }
}


