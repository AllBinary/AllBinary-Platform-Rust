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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Enumeration;
use super::*;
// use crate::java::util::Enumeration::Enumeration;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::LayerInterfaceFactory::LayerInterfaceFactory;
use crate::org::allbinary::layer::LayerInterfaceVisitor::LayerInterfaceVisitor;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::EnumerationUtil::EnumerationUtil;
use crate::java::lang::Exception::*;
use super::LayerPlacementInterface::LayerPlacementInterface;
use super::LayerPlacementType::LayerPlacementType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerPlacer {
    pub enumerationUtil: Option<Rc<RefCell<EnumerationUtil>>>,
    pub layerInterfaceVisitor: Option<Rc<RefCell<dyn LayerInterfaceVisitor>>>,
    pub dimension: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerPlacer
impl crate::java::lang::JavaCycles::JavaTrace for LayerPlacer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.enumerationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerInterfaceVisitor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.dimension, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.enumerationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerInterfaceVisitor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.dimension);
    }
}


impl LayerPlacer {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layerInterfaceVisitor: Option<Rc<RefCell<dyn LayerInterfaceVisitor>>>, mut dimension: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Self {
        let mut this = Self {
            enumerationUtil: None,
            layerInterfaceVisitor: None,
            dimension: None,
        };
        this.enumerationUtil = EnumerationUtil::getInstance();
        this.layerInterfaceVisitor = layerInterfaceVisitor.clone();
        this.dimension = dimension.clone();
        this
    }

    pub fn new(mut layerInterfaceVisitor: Option<Rc<RefCell<dyn LayerInterfaceVisitor>>>, mut dimension: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerInterfaceVisitor, dimension))))
    }
    

    // throws Exception
    pub fn processList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) };
        let mut layerPlacementInterface: Option<Rc<RefCell<dyn LayerPlacementInterface>>> = None;
        for index in (0..size) {
            layerPlacementInterface = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn LayerPlacementInterface>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            { let java_arguments = (layerPlacementInterface.clone(),); crate::org::allbinary::game::layer::LayerPlacer::LayerPlacerDyn::process(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::LayerPlacer::LayerPlacerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    // throws Exception
    pub fn process(&mut self, mut layerPlacementInterface: Option<Rc<RefCell<dyn LayerPlacementInterface>>>) {
        let mut relativePoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = { let java_arguments = (layerPlacementInterface.clone(),); crate::org::allbinary::game::layer::LayerPlacer::LayerPlacerDyn::getPoint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::LayerPlacer::LayerPlacerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut layerInterfaceFactory: Option<Rc<RefCell<LayerInterfaceFactory>>> = LayerInterfaceFactory::getInstance();
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(layerPlacementInterface).getInstance();
        let mut enumeration: Option<Rc<RefCell<dyn Enumeration>>> = jcall!(hashtable).keys();
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = None;
        let mut layerHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = None;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
        while jcall!(self.enumerationUtil).hasMoreElements(enumeration.clone()) {
            point = { let java_value = ({ let erased = (jcall!(self.enumerationUtil).nextElement(enumeration.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::GPoint::GPoint>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>) }) }).clone(); java_value };
            layerHashtable = { let java_value = ({ let java_object = (jcall!(hashtable).get(crate::java::lang::JavaSelf::java_box_reference(point.clone()))).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            x = { let java_value = (({ let java_value = jcall!(point).getX(); java_value }) + jcall!(relativePoint).getX()).clone(); java_value };
            y = { let java_value = (({ let java_value = jcall!(point).getY(); java_value }) + jcall!(relativePoint).getY()).clone(); java_value };
            z = { let java_value = (({ let java_value = jcall!(point).getZ(); java_value }) + jcall!(relativePoint).getZ()).clone(); java_value };
            layerInterface = { let java_value = (jcall!(layerInterfaceFactory).getNexInstance(layerHashtable.clone(), x.clone(), y.clone(), z.clone())).clone(); java_value };
            jcall!(self.layerInterfaceVisitor).visit(layerInterface.clone());
        }
    }
    

    // throws Exception
    pub fn getPoint(&mut self, mut layerPlacementInterface: Option<Rc<RefCell<dyn LayerPlacementInterface>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut layerPlacementType: Option<Rc<RefCell<LayerPlacementType>>> = jcall!(layerPlacementInterface).getLayerType();
        if match (&layerPlacementType, &({ let java_field = jcall!(LayerPlacementTypeFactory::LayerPlacementTypeFactory::getInstance()).MAP.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut width: i32 = jcall!(layerPlacementInterface).getWidth();
            let mut height: i32 = jcall!(layerPlacementInterface).getHeight();
            let mut x: i32 = ((jcall!(self.dimension).getX() - width) / 2);
            let mut y: i32 = ((jcall!(self.dimension).getY() - height) / 2);
            return jcall!(pointFactory).createXY(x.clone(), y.clone());
        } else if match (&layerPlacementType, &({ let java_field = jcall!(LayerPlacementTypeFactory::LayerPlacementTypeFactory::getInstance()).UP.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut width: i32 = jcall!(layerPlacementInterface).getWidth();
            let mut height: i32 = jcall!(layerPlacementInterface).getHeight();
            let mut x: i32 = ((jcall!(self.dimension).getX() - width) / 2);
            let mut y: i32 = -height;
            return jcall!(pointFactory).createXY(x.clone(), y.clone());
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("PlacementType Not Recognized"))));
        }
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            enumerationUtil: None,
            layerInterfaceVisitor: None,
            dimension: None,
        }
    }
}
pub trait LayerPlacerDyn: std::any::Any {
    fn as_LayerPlacer(&self) -> &LayerPlacer;
    fn as_LayerPlacer_mut(&mut self) -> &mut LayerPlacer;
    fn processList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { LayerPlacer::processList(self.as_LayerPlacer_mut(), list) }
    fn process(&mut self, mut layerPlacementInterface: Option<Rc<RefCell<dyn LayerPlacementInterface>>>) { LayerPlacer::process(self.as_LayerPlacer_mut(), layerPlacementInterface) }
    fn getPoint(&mut self, mut layerPlacementInterface: Option<Rc<RefCell<dyn LayerPlacementInterface>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> { LayerPlacer::getPoint(self.as_LayerPlacer_mut(), layerPlacementInterface) }
}
impl LayerPlacerDyn for LayerPlacer {
    fn as_LayerPlacer(&self) -> &LayerPlacer { self }
    fn as_LayerPlacer_mut(&mut self) -> &mut LayerPlacer { self }
}


