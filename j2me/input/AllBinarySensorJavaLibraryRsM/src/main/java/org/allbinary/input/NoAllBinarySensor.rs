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
// package org.allbinary.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::AllBinarySensor::AllBinarySensor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoAllBinarySensor {
    pub base: AllBinarySensor,
}

pub static NoAllBinarySensor_instance: crate::JavaStatic<Option<Rc<RefCell<NoAllBinarySensor>>>> = crate::JavaStatic::new(|| NoAllBinarySensor::new());

impl NoAllBinarySensor {
    

    pub fn getInstance() -> Option<Rc<RefCell<NoAllBinarySensor>>> {
        return NoAllBinarySensor_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AllBinarySensor::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::AllBinarySensorListener::AllBinarySensorListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensorListener::AllBinarySensorListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NoAllBinarySensor AllBinarySensor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NoAllBinarySensor AllBinarySensor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NoAllBinarySensor {
    type Target = AllBinarySensor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoAllBinarySensor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn for NoAllBinarySensor {
    fn as_AllBinarySensor(&self) -> &crate::org::allbinary::input::AllBinarySensor::AllBinarySensor { &self.base }
    fn as_AllBinarySensor_mut(&mut self) -> &mut crate::org::allbinary::input::AllBinarySensor::AllBinarySensor { &mut self.base }
}
impl crate::org::allbinary::input::AllBinarySensorListener::AllBinarySensorListener for NoAllBinarySensor {
    fn onSensorChange(&mut self) { crate::org::allbinary::input::AllBinarySensor::AllBinarySensor::onSensorChange(crate::org::allbinary::input::AllBinarySensor::AllBinarySensorDyn::as_AllBinarySensor_mut(self)) }
}


