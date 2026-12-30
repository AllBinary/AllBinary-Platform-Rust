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
// package org.allbinary.game.ag.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::bounds::BoundsVisitorInterface::BoundsVisitorInterface;
use crate::org::allbinary::game::physics::velocity::VelocityInterface::VelocityInterface;
use crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface;
use crate::org::allbinary::layer::LayerInterface::LayerInterface;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ReverseVelocityBoundsVisitor {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub velocityInterface: Option<Rc<RefCell<dyn VelocityInterface>>>,
    pub layerInterface: Option<Rc<RefCell<dyn LayerInterface>>>,
}

impl BoundsVisitorInterface for ReverseVelocityBoundsVisitor {
    fn getX(&mut self) -> i32 { Self::getX(self) }
    fn getY(&mut self) -> i32 { Self::getY(self) }
    fn maxX(&mut self) { Self::maxX(self) }
    fn maxY(&mut self) { Self::maxY(self) }
    fn minX(&mut self) { Self::minX(self) }
    fn minY(&mut self) { Self::minY(self) }
}

impl ReverseVelocityBoundsVisitor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layerInterface: Option<Rc<RefCell<dyn LayerInterface>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            velocityInterface: None,
            layerInterface: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.layerInterface = layerInterface.clone();
        let mut velocityInterfaceCompositeInterface: Option<Rc<RefCell<dyn VelocityInterfaceCompositeInterface>>> = { let source = (layerInterface).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn VelocityInterfaceCompositeInterface, _>(&source).expect("ClassCastException: incompatible Java interface")) };
        this.velocityInterface = { let java_value = ({ let reference = (jcall!(velocityInterfaceCompositeInterface).getVelocityProperties()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VelocityInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) }).clone(); java_value };
        this
    }

    pub fn new(mut layerInterface: Option<Rc<RefCell<dyn LayerInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(layerInterface))))
    }
    

    pub fn getX(&mut self) -> i32 {
        return jcall!(self.layerInterface).getXP();
    }
    

    pub fn getY(&mut self) -> i32 {
        return jcall!(self.layerInterface).getYP();
    }
    

    pub fn minX(&mut self) {
        if jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityXBasicDecimalP(); receiver }).getUnscaled() < 0_i64 {
            jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityXBasicDecimalP(); receiver }).multiplyint(-1);
        }
    }
    

    pub fn maxX(&mut self) {
        if jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityXBasicDecimalP(); receiver }).getUnscaled() > 0_i64 {
            jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityXBasicDecimalP(); receiver }).multiplyint(-1);
        }
    }
    

    pub fn minY(&mut self) {
        if jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityYBasicDecimalP(); receiver }).getUnscaled() < 0_i64 {
            jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityYBasicDecimalP(); receiver }).multiplyint(-1);
        }
    }
    

    pub fn maxY(&mut self) {
        if jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityYBasicDecimalP(); receiver }).getUnscaled() > 0_i64 {
            jcall!({ let receiver = jcall!(self.velocityInterface).getVelocityYBasicDecimalP(); receiver }).multiplyint(-1);
        }
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            velocityInterface: None,
            layerInterface: None,
        }
    }
}
pub trait ReverseVelocityBoundsVisitorDyn: std::any::Any + crate::org::allbinary::bounds::BoundsVisitorInterface::BoundsVisitorInterface {
    fn as_ReverseVelocityBoundsVisitor(&self) -> &ReverseVelocityBoundsVisitor;
    fn as_ReverseVelocityBoundsVisitor_mut(&mut self) -> &mut ReverseVelocityBoundsVisitor;
}
impl ReverseVelocityBoundsVisitorDyn for ReverseVelocityBoundsVisitor {
    fn as_ReverseVelocityBoundsVisitor(&self) -> &ReverseVelocityBoundsVisitor { self }
    fn as_ReverseVelocityBoundsVisitor_mut(&mut self) -> &mut ReverseVelocityBoundsVisitor { self }
}


