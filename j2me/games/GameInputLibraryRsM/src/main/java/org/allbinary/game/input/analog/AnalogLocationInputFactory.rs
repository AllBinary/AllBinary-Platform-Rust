// Generated Code Do Not Modify
// package org.allbinary.game.input.analog
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::AnalogLocationInput::AnalogLocationInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnalogLocationInputFactory {
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnalogLocationInputFactory
impl crate::java::lang::JavaCycles::JavaTrace for AnalogLocationInputFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
    }
}

pub static AnalogLocationInputFactory_instance: crate::JavaStatic<Option<Rc<RefCell<AnalogLocationInputFactory>>>> = crate::JavaStatic::new(|| AnalogLocationInputFactory::new());

impl AnalogLocationInputFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AnalogLocationInputFactory>>> {
        return AnalogLocationInputFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            list: None,
        };
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn addPlayer(&mut self, mut playerInputId: i32) {
        let mut analogLocationInput: Option<Rc<RefCell<AnalogLocationInput>>> = crate::org::allbinary::game::input::analog::AnalogLocationInput::AnalogLocationInput_NULL_ANALOG_LOCATION_INPUT.with(Clone::clone).clone();
        if playerInputId < jcall!(self.list).size() {
            analogLocationInput = { let java_value = ({ let java_object = (jcall!(self.list).get(playerInputId.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<AnalogLocationInput>>>>().expect("ClassCastException").clone()) }).clone(); java_value };
        }
        if match (&analogLocationInput, &crate::org::allbinary::game::input::analog::AnalogLocationInput::AnalogLocationInput_NULL_ANALOG_LOCATION_INPUT.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            analogLocationInput = AnalogLocationInput::new(playerInputId.clone());
            jcall!(self.list).add(crate::java_into_object(analogLocationInput.clone()));
        }
    }
    

    pub fn getInstanceForPlayer(&mut self, mut playerInputId: i32) -> Option<Rc<RefCell<AnalogLocationInput>>> {
        return { let java_object = (jcall!(self.list).get(playerInputId.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<AnalogLocationInput>>>>().expect("ClassCastException").clone()) };
    }
    

    pub fn getList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.list.clone();
    }
}

