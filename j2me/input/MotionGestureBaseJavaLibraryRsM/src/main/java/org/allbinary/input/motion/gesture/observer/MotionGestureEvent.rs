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
// package org.allbinary.input.motion.gesture.observer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::input::motion::gesture::MotionGestureInput::MotionGestureInput;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::string::CommonLabels::CommonLabels;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

fn java_string_hash(text: &str) -> i32 {
    text.chars().fold(0i32, |hash, character| hash.wrapping_mul(31).wrapping_add(character as i32))
}

pub struct MotionGestureEvent {
    pub base: AllBinaryEventObject,
    pub motionGesture: Option<Rc<RefCell<MotionGestureInput>>>,
    pub id: i32,
    pub previousPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub currentPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub commonLabels: Option<Rc<RefCell<CommonLabels>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MotionGestureEvent
impl crate::java::lang::JavaCycles::JavaTrace for MotionGestureEvent {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.motionGesture, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.previousPoint, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.currentPoint, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonLabels, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.motionGesture);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.previousPoint);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.currentPoint);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonLabels);
    }
}

pub static MotionGestureEvent_PREVIOUS: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" Previous: "));
pub static MotionGestureEvent_HASHCODE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" hashcode: "));

impl MotionGestureEvent {
    

    pub fn new_struct(mut source: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut id: i32, mut motionGesture: Option<Rc<RefCell<MotionGestureInput>>>) -> Self {
        let mut this = Self {
            base: AllBinaryEventObject::new_struct(source.clone()),
            motionGesture: None,
            id: 0,
            previousPoint: None,
            currentPoint: None,
            commonLabels: None,
        };
        this.motionGesture = ({ let java_field = jcall!(TouchMotionGestureFactory::getInstance()).NO_MOTION.clone(); java_field }).clone();
        this.previousPoint = ({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone();
        this.currentPoint = ({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone();
        this.commonLabels = CommonLabels::getInstance();
        // super(...) is in the struct literal above
        this.id = id.clone();
        { let java_arguments = (motionGesture.clone(),); this.setMotionGesture(java_arguments.0) };
        this
    }

    pub fn new(mut source: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut id: i32, mut motionGesture: Option<Rc<RefCell<MotionGestureInput>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(source, id, motionGesture)))))
    }
    

    pub fn getMotionGesture(&mut self) -> Option<Rc<RefCell<MotionGestureInput>>> {
        return self.motionGesture.clone();
    }
    

    pub fn setMotionGesture(&mut self, mut motionGesture: Option<Rc<RefCell<MotionGestureInput>>>) {
        self.motionGesture = motionGesture.clone();
    }
    

    pub fn getPreviousPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.previousPoint.clone();
    }
    

    pub fn setPreviousPoint(&mut self, mut previousPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.previousPoint = previousPoint.clone();
    }
    

    pub fn getCurrentPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.currentPoint.clone();
    }
    

    pub fn setCurrentPoint(&mut self, mut currentPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.currentPoint = currentPoint.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java_into_object(self.motionGesture.clone())); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.commonLabels).CURRENT.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java_into_object(self.currentPoint.clone())); java_argument });
        jcall!(stringBuffer).append(MotionGestureEvent_PREVIOUS.with(Clone::clone).clone());
        jcall!(stringBuffer).append({ let java_argument = jcall!(stringUtil).toString(crate::java_into_object(self.previousPoint.clone())); java_argument });
        jcall!(stringBuffer).append(MotionGestureEvent_HASHCODE.with(Clone::clone).clone());
        jcall!(stringBuffer).appendint({ let java_argument = jcall!(TsUtil::getInstance()).hashCode(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::input::motion::gesture::observer::MotionGestureEvent::MotionGestureEvent>(crate::java::lang::JavaSelf::java_self_address(&*self)))); java_argument });
        return jcall!(stringBuffer).toString();
    }
    

    pub fn getId(&mut self) -> i32 {
        return self.id.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MotionGestureEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MotionGestureEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AllBinaryEventObject::default_struct(),
            motionGesture: None,
            id: 0,
            previousPoint: None,
            currentPoint: None,
            commonLabels: None,
        }
    }
}
impl std::ops::Deref for MotionGestureEvent {
    type Target = AllBinaryEventObject;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MotionGestureEvent {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn for MotionGestureEvent {
    fn as_AllBinaryEventObject(&self) -> &crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &self.base }
    fn as_AllBinaryEventObject_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &mut self.base }
}


