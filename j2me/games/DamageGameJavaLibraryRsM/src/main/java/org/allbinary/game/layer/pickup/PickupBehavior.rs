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
// package org.allbinary.game.layer.pickup
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::health::HealthInterfaceCompositeInterface::HealthInterfaceCompositeInterface;
use crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::game::part::CountedLayerInterfaceFactoryPart::CountedLayerInterfaceFactoryPart;
use crate::org::allbinary::game::part::PartInterface::PartInterface;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::PickupBehaviorInterface::PickupBehaviorInterface;
use super::PickupProcessorInterface::PickupProcessorInterface;
use super::PickedUpLayerInterfaceFactoryInterface::PickedUpLayerInterfaceFactoryInterface;
use super::PickedUpLayerType::PickedUpLayerType;
use super::PickedUpLayerTypeFactory::PickedUpLayerTypeFactory;
use super::CountedPickedUpLayerInterfaceFactoryInterface::CountedPickedUpLayerInterfaceFactoryInterface;
use super::PickedUpLayerInterface::PickedUpLayerInterface;
use super::CountedPickedUpLayerInterfaceFactory::CountedPickedUpLayerInterfaceFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PickupBehavior {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub countedIndex: i32,
    pub ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PickupBehavior
impl crate::java::lang::JavaCycles::JavaTrace for PickupBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ownerLayerInterface, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ownerLayerInterface);
    }
}

pub static mut PickupBehavior_NULL_PICKUP_BEHAVIOR: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
impl PickupBehaviorInterface for PickupBehavior {
    fn doPickup(&mut self, mut pickupProcessorInterface: Option<Rc<RefCell<dyn PickupProcessorInterface>>>) { Self::doPickup(self, pickupProcessorInterface) }
    fn doPickupLayer(&mut self, mut pickupLayerInterface: Option<Rc<RefCell<dyn PickedUpLayerInterface>>>) { Self::doPickupLayer(self, pickupLayerInterface) }
}

impl PickupBehavior {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getNullInstance() -> Option<Rc<RefCell<PickupBehavior>>> {
        if match (&unsafe { PickupBehavior_NULL_PICKUP_BEHAVIOR.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *PickupBehavior_NULL_PICKUP_BEHAVIOR = crate::java::lang::JavaSelf::java_box_reference(PickupBehavior::new({ let java_argument = CollidableCompositeLayer::getNullInstance(); java_argument }, 0)) };
        }
        return { let java_object = (unsafe { PickupBehavior_NULL_PICKUP_BEHAVIOR.clone() }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<PickupBehavior>>>>().expect("ClassCastException").clone() }) };
    }
    

    pub fn new_struct(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut countedIndex: i32) -> Self {
        let mut this = Self {
            logUtil: None,
            countedIndex: 0,
            ownerLayerInterface: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.ownerLayerInterface = ownerLayerInterface.clone();
        this.countedIndex = countedIndex.clone();
        this
    }

    pub fn new(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>, mut countedIndex: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(ownerLayerInterface, countedIndex)))))
    }
    

    pub fn doPickup(&mut self, mut pickupProcessorInterface: Option<Rc<RefCell<dyn PickupProcessorInterface>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut healthInterfaceCompositeInterface: Option<Rc<RefCell<dyn HealthInterfaceCompositeInterface>>> = { let reference = (self.ownerLayerInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn HealthInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
            if jcall!({ let receiver = jcall!(healthInterfaceCompositeInterface).getHealthInterface(); receiver }).isAlive() {
                jcall!(pickupProcessorInterface).process(self.ownerLayerInterface.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("doPickup"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn doPickupLayer(&mut self, mut pickupLayerInterface: Option<Rc<RefCell<dyn PickedUpLayerInterface>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut pickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>> = jcall!(pickupLayerInterface).getPickedUpLayerInterfaceFactoryInterface();
            let mut pickedUpLayerType: Option<Rc<RefCell<PickedUpLayerType>>> = jcall!(pickedUpLayerInterfaceFactoryInterface).getPickedUpLayerType();
            let mut pickedUpLayerTypeFactory: Option<Rc<RefCell<PickedUpLayerTypeFactory>>> = PickedUpLayerTypeFactory::getInstance();
            if match (&pickedUpLayerType, &({ let java_field = jcall!(pickedUpLayerTypeFactory).BEAM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&pickedUpLayerType, &({ let java_field = jcall!(pickedUpLayerTypeFactory).MINE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&pickedUpLayerType, &({ let java_field = jcall!(pickedUpLayerTypeFactory).PROJECTILE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&pickedUpLayerType, &({ let java_field = jcall!(pickedUpLayerTypeFactory).ENHANCEMENT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                self.add({ let source = (pickedUpLayerInterfaceFactoryInterface).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn CountedPickedUpLayerInterfaceFactoryInterface, _>(&source).expect("ClassCastException: incompatible Java interface")) });
            } else if match (&jcall!(pickedUpLayerInterfaceFactoryInterface).getPickedUpLayerType(), &({ let java_field = jcall!(pickedUpLayerTypeFactory).PART.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = (self.ownerLayerInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                jcall!(collidableDestroyableDamageableLayer).addPart(pickedUpLayerInterfaceFactoryInterface.clone());
            } else if match (&pickedUpLayerType, &({ let java_field = jcall!(pickedUpLayerTypeFactory).NONE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            } else {
                let mut pickupProcessorInterface: Option<Rc<RefCell<dyn PickupProcessorInterface>>> = { let source = (pickedUpLayerInterfaceFactoryInterface).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn PickupProcessorInterface, _>(&source).expect("ClassCastException: incompatible Java interface")) };
                self.doPickup(pickupProcessorInterface.clone());
            }
            jcall!(pickupLayerInterface).setPickedUp();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            PreLogUtil::putOE(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("doPickup"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn add(&mut self, mut countedPickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn CountedPickedUpLayerInterfaceFactoryInterface>>>) {
        let mut partIndex: i32 = jcall!(countedPickedUpLayerInterfaceFactoryInterface).getId() + self.countedIndex;
        self.addAt(countedPickedUpLayerInterfaceFactoryInterface.clone(), partIndex.clone());
    }
    

    pub fn addAt(&mut self, mut countedPickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn CountedPickedUpLayerInterfaceFactoryInterface>>>, mut partIndex: i32) {
        let mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = (self.ownerLayerInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        let mut countedLayerInterfaceFactory: Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> = (jcall!(collidableDestroyableDamageableLayer).getPartInterfaceArray()[(partIndex) as usize]).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<CountedLayerInterfaceFactoryPart>() }, "ClassCastException: not a CountedLayerInterfaceFactoryPart"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<CountedLayerInterfaceFactoryPart>) } });
        { let java_receiver = countedLayerInterfaceFactory.clone(); let java_arguments = (({ let java_value = jcall!(countedLayerInterfaceFactory).getTotal(); java_value }) + jcall!(countedPickedUpLayerInterfaceFactoryInterface).getTotal(),); jcall!(java_receiver).setTotal(java_arguments.0); };
    }
    

    pub fn getFirstAvailableCountedLayerInterfaceFactory(&mut self, mut pickedUpLayerTypeArray: Vec<Option<Rc<RefCell<PickedUpLayerType>>>>) -> Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> {
        let mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = (self.ownerLayerInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(collidableDestroyableDamageableLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut nextCountedLayerInterfaceFactory: Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> = None;
        let mut countedPickedUpLayerInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::pickup::CountedPickedUpLayerInterfaceFactory::CountedPickedUpLayerInterfaceFactoryDyn>>> = None;
        for index in (self.countedIndex..size) {
            nextCountedLayerInterfaceFactory = { let java_value = ((jcall!(collidableDestroyableDamageableLayer).getPartInterfaceArray()[(index) as usize]).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<CountedLayerInterfaceFactoryPart>() }, "ClassCastException: not a CountedLayerInterfaceFactoryPart"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<CountedLayerInterfaceFactoryPart>) } })).clone(); java_value };
            countedPickedUpLayerInterfaceFactory = { let java_value = (jcall!(nextCountedLayerInterfaceFactory).getCountedPickedUpLayerInterfaceFactory()).clone(); java_value };
            {
                let mut index2: i32 = (pickedUpLayerTypeArray.len() as i32).clone();
                while { index2 -= 1; index2 } >= 0 {
                if match (&{ let java_arguments = (); crate::org::allbinary::game::layer::pickup::PickedUpLayerInterfaceFactoryInterface::PickedUpLayerInterfaceFactoryInterface::getPickedUpLayerType(jcall!(countedPickedUpLayerInterfaceFactory)) }, &pickedUpLayerTypeArray[(index2) as usize]) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    if jcall!(nextCountedLayerInterfaceFactory).getTotal() > 0 {
                        return nextCountedLayerInterfaceFactory.clone();
                    }
                }
                }
            }
        }
        return crate::org::allbinary::game::part::CountedLayerInterfaceFactoryPart::CountedLayerInterfaceFactoryPart_NULL_COUNTED_LAYER_INTERFACE_FACTORY.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getCountedLayerInterfaceFactoryForSlot(&mut self, mut slotIndex: i32) -> Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> {
        let mut currentSlot: i32 = 0;
        let mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = (self.ownerLayerInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(collidableDestroyableDamageableLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut nextCountedLayerInterfaceFactory: Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> = None;
        for index in (self.countedIndex..size) {
            nextCountedLayerInterfaceFactory = { let java_value = ((jcall!(collidableDestroyableDamageableLayer).getPartInterfaceArray()[(index) as usize]).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<CountedLayerInterfaceFactoryPart>() }, "ClassCastException: not a CountedLayerInterfaceFactoryPart"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<CountedLayerInterfaceFactoryPart>) } })).clone(); java_value };
            if jcall!(nextCountedLayerInterfaceFactory).getTotal() > 0 {
                if currentSlot == slotIndex {
                    return nextCountedLayerInterfaceFactory.clone();
                } else {
                    currentSlot += 1;
                }
            }
        }
        return crate::org::allbinary::game::part::CountedLayerInterfaceFactoryPart::CountedLayerInterfaceFactoryPart_NULL_COUNTED_LAYER_INTERFACE_FACTORY.with(Clone::clone).clone();
    }
    

    pub fn getCountedIndex(&mut self) -> i32 {
        return self.countedIndex.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn PickupBehaviorInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PickupBehaviorInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PickupBehavior ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            countedIndex: 0,
            ownerLayerInterface: None,
        }
    }
}

