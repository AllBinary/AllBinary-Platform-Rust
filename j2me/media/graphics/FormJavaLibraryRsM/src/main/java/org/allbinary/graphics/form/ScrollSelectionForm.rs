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
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::RectangleCollisionUtil::RectangleCollisionUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::PaintableForm::PaintableForm;
use super::ItemPaintableFactory::ItemPaintableFactory;
use super::ItemIndexPaintable::ItemIndexPaintable;
use super::ItemIndexDx::ItemIndexDx;
use super::ItemPaintable::ItemPaintable;
use super::FormTypeFactory::FormTypeFactory;
use super::ScrollSelectionFormTempHorizontalPaintable::ScrollSelectionFormTempHorizontalPaintable;
use super::ScrollSelectionFormTempHorizontalDx::ScrollSelectionFormTempHorizontalDx;
use super::ScrollSelectionFormVerticalPaintable::ScrollSelectionFormVerticalPaintable;
use super::ScrollSelectionFormVericalDx::ScrollSelectionFormVericalDx;
use super::ScrollSelectionFormHorizontalPaintable::ScrollSelectionFormHorizontalPaintable;
use super::ScrollSelectionFormHorizontalDx::ScrollSelectionFormHorizontalDx;
use super::FormType::FormType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScrollSelectionForm {
    pub base: PaintableForm,
    pub rectangleCollisionUtil: Option<Rc<RefCell<RectangleCollisionUtil>>>,
    pub border: i32,
    pub halfBorder: i32,
    pub buttonBasicColor: Option<Rc<RefCell<BasicColor>>>,
    pub scrollSelectionFormFormTypeItemIndexPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>>,
    pub formTypeItemIndexDx: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexDx::ItemIndexDxDyn>>>,
    pub paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>>>,
    pub adjustedExtraBorder: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ScrollSelectionForm
impl crate::java::lang::JavaCycles::JavaTrace for ScrollSelectionForm {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangleCollisionUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.buttonBasicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.scrollSelectionFormFormTypeItemIndexPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.formTypeItemIndexDx, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintable, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangleCollisionUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.buttonBasicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.scrollSelectionFormFormTypeItemIndexPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.formTypeItemIndexDx);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintable);
    }
}

pub static mut ScrollSelectionForm_NULL_SCROLL_SELECTION_FORM: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
pub static mut ScrollSelectionForm_NULL_SCROLL_SELECTION_HORIZONTAL_FORM: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
pub static ScrollSelectionForm_INSIDE_FORM: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" inside form"));
pub static ScrollSelectionForm_IS_IN_FORM: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("isInForm"));
pub static ScrollSelectionForm_GET_SELECTED_INDEX: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("getSelectedIndexForPoint"));

impl ScrollSelectionForm {
    

    pub fn createForm(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut border: i32, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if match (&formPaintableFactory, &ItemPaintableFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                return Some(ScrollSelectionForm::new(title.clone(), items.clone(), formPaintableFactory.clone(), border.clone(), -3, backgroundBasicColor.clone(), foregroundBasicColor.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            } else {
                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
                let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
                jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(logUtil.clone()), ({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone());
                return Some(PaintableForm::getNullPaintableForm());
            }None
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(logUtil.clone()), ({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            return PaintableForm::getNullPaintableForm();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
    

    pub fn getNullScrollSelectionForm() -> Option<Rc<RefCell<dyn ScrollSelectionFormDyn>>> {
        if match (&unsafe { ScrollSelectionForm_NULL_SCROLL_SELECTION_FORM.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *ScrollSelectionForm_NULL_SCROLL_SELECTION_FORM = { let assigned = crate::java::lang::JavaSelf::java_box_reference(ScrollSelectionForm::createForm({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, vec![None; (0) as usize], { let java_argument = ItemPaintableFactory::getInstance(); java_argument }, 0, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLACK.clone(); java_field }).clone(); java_argument }, ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone())); assigned } };
        }
        return { let erased = (unsafe { ScrollSelectionForm_NULL_SCROLL_SELECTION_FORM.clone() }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn ScrollSelectionFormDyn>>>>() { return view.clone(); } if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn ScrollSelectionFormDyn, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn ScrollSelectionFormDyn>>) }) };
    }
    

    pub fn getNullScrollSelectionFormHorizontal() -> Option<Rc<RefCell<dyn ScrollSelectionFormDyn>>> {
        if match (&unsafe { ScrollSelectionForm_NULL_SCROLL_SELECTION_HORIZONTAL_FORM.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *ScrollSelectionForm_NULL_SCROLL_SELECTION_HORIZONTAL_FORM = { let assigned = crate::java::lang::JavaSelf::java_box_reference(ScrollSelectionForm::createForm({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, vec![None; (0) as usize], { let java_argument = ItemPaintableFactory::getInstance(); java_argument }, 0, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLACK.clone(); java_field }).clone(); java_argument }, ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone())); assigned } };
        }
        return { let erased = (unsafe { ScrollSelectionForm_NULL_SCROLL_SELECTION_HORIZONTAL_FORM.clone() }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn ScrollSelectionFormDyn>>>>() { return view.clone(); } if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn ScrollSelectionFormDyn, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn ScrollSelectionFormDyn>>) }) };
    }
    

    pub fn new_struct(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut border: i32, mut adjustedExtraBorder: i32, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(title, items, formPaintableFactory, border, adjustedExtraBorder, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut border: i32, mut adjustedExtraBorder: i32, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(title.clone(), items.clone(), backgroundBasicColor.clone(), foregroundBasicColor.clone());
        this.rectangleCollisionUtil = RectangleCollisionUtil::getInstance();
        this.scrollSelectionFormFormTypeItemIndexPaintable = ItemIndexPaintable::getInstance();
        this.formTypeItemIndexDx = ItemIndexDx::getInstance();
        this.paintable = ItemPaintableFactory::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintable::ItemPaintableDyn>>);
        // super(...) is in the struct literal above
        this.adjustedExtraBorder = adjustedExtraBorder.clone();
        this.buttonBasicColor = foregroundBasicColor.clone();
        this.border = border.clone();
        this.halfBorder = (border >> 1);
        this.paintable = { let java_value = (jcall!(formPaintableFactory).getInstanceItemPaintable(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)))).clone(); java_value };
    }

    pub fn new(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut border: i32, mut adjustedExtraBorder: i32, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(title, items, formPaintableFactory, border, adjustedExtraBorder, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    // throws Exception
    pub fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut formType: Option<Rc<RefCell<FormType>>>) {
        { let java_arguments = (rectangle.clone(), formType.clone(),); self.base.init(java_arguments.0, java_arguments.1) };
        let mut formTypeFactory: Option<Rc<RefCell<FormTypeFactory>>> = FormTypeFactory::getInstance();
        if match (&formType, &({ let java_field = jcall!(formTypeFactory).HORIZONTAL_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.scrollSelectionFormFormTypeItemIndexPaintable = ScrollSelectionFormHorizontalPaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>);
            self.formTypeItemIndexDx = ScrollSelectionFormHorizontalDx::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexDx::ItemIndexDxDyn>>);
        } else if match (&formType, &({ let java_field = jcall!(formTypeFactory).VERTICAL_CENTER_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.scrollSelectionFormFormTypeItemIndexPaintable = ScrollSelectionFormVerticalPaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>);
            self.formTypeItemIndexDx = ScrollSelectionFormVericalDx::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexDx::ItemIndexDxDyn>>);
        } else if match (&formType, &({ let java_field = jcall!(formTypeFactory).TEMP_HORIZONTAL_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.scrollSelectionFormFormTypeItemIndexPaintable = ScrollSelectionFormTempHorizontalPaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>);
            self.formTypeItemIndexDx = ScrollSelectionFormTempHorizontalDx::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexDx::ItemIndexDxDyn>>);
        } else if match (&formType, &({ let java_field = jcall!(formTypeFactory).NULL_FORM_TYPE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(formTypeFactory).UNK.clone(); java_field }).clone())));
        }
    }
    

    pub fn paintItemHorizontal(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 {
        let mut width: i32 = jcall!(item).getMinimumWidth();
        return x + width + self.border;
    }
    

    pub fn paintItemVertical(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 {
        let mut height: i32 = jcall!(item).getMinimumHeight();
        return y + height + self.border;
    }
    

    pub fn paintItemTempHorizontal(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 {
        return 0;
    }
    

    pub fn getSelectedIndexForPointHorizontalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 {
        return dx - self.halfBorder;
    }
    

    pub fn getSelectedIndexForPointVerticalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 {
        return dx + { let java_arguments = (item.clone(),); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getDiffX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn getSelectedIndexForPointTempHorizontalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 {
        return dx + { let java_arguments = (item.clone(),); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getDiffX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn append(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 {
        return { let java_arguments = (item.clone(),); self.base.append(java_arguments.0) };
    }
    

    // throws Exception
    pub fn getSelectedItem(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>> {
        let mut index: i32 = { let java_arguments = (point.clone(),); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getSelectedIndexForPoint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if index != -1 {
            return { let java_arguments = (index.clone(),); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::get(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            return ABCustomItem::getNullInstance();
        }
    }
    

    // throws Exception
    pub fn getItemIndex(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 {
        let mut nextItem: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>> = None;
        let mut size: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::size(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        for index in (0..size) {
            nextItem = ({ let java_arguments = (index.clone(),); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::get(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) }).clone();
            if match (&nextItem, &item) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                return index.clone();
            }
        }
        return -1;
    }
    

    pub fn getStartIndex(&mut self) -> i32 {
        return 0;
    }
    

    // throws Exception
    pub fn getSelectedIndexForPoint(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> i32 {
        let mut start: i32 = { let java_arguments = (); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getStartIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut size: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::size(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut dx: i32 = { let java_arguments = (); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getDx(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut dy: i32 = { let java_arguments = (); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getDy(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut formTypeFactory: Option<Rc<RefCell<FormTypeFactory>>> = FormTypeFactory::getInstance();
        let mut commonLabels: Option<Rc<RefCell<CommonLabels>>> = CommonLabels::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).START_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(start.clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = (({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone(),); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).TOTAL_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(size.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ScrollSelectionForm_GET_SELECTED_INDEX.with(Clone::clone).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>> = None;
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        let mut diffX: i32 = 0;
        for index in (start..size) {
            item = { let java_arguments = (index.clone(),); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::get(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            width = { let java_value = (jcall!(item).getMinimumWidth()).clone(); java_value };
            height = { let java_value = (jcall!(item).getMinimumHeight()).clone(); java_value };
            diffX = { let java_value = (
{ let offsets = self.formTypeItemIndexDx.clone(); let kind = std::any::Any::type_id(&*jcall!(offsets));
  if kind == std::any::TypeId::of::<ScrollSelectionFormHorizontalDx>() { self.getSelectedIndexForPointHorizontalDx(index.clone(), item.clone(), dx.clone(), dy.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormTempHorizontalDx>() { self.getSelectedIndexForPointTempHorizontalDx(index.clone(), item.clone(), dx.clone(), dy.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormVericalDx>() { self.getSelectedIndexForPointVerticalDx(index.clone(), item.clone(), dx.clone(), dy.clone()) }
  else { jcall!(offsets).getDx(index.clone(), item.clone(), dx.clone(), dy.clone()) } }
).clone(); java_value };
            if { let java_receiver = self.rectangleCollisionUtil.clone(); let java_arguments = (diffX.clone(), dy - self.halfBorder, diffX + width + self.border, dy + height + self.halfBorder + 1, { let java_argument = jcall!(point).getX(); java_argument }, { let java_argument = jcall!(point).getY(); java_argument },); let java_result = jcall!(java_receiver).isInside(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); java_result } {
                { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).ITEM_LABEL.clone(); java_field }).clone());
                { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(item).getLabel(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
                { let java_receiver = stringBuffer.clone(); let java_arguments = (({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone(),); jcall!(java_receiver).append(java_arguments.0); };
                jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).INDEX_LABEL.clone(); java_field }).clone());
                jcall!(stringBuffer).appendint(index.clone());
                { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ScrollSelectionForm_GET_SELECTED_INDEX.with(Clone::clone).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                return index.clone();
            }
            if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).HORIZONTAL_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                dx = dx + width + self.border;
                if dx > jcall!(self.rectangle).getMaxX() {
                    break;
                }
            } else if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).VERTICAL_CENTER_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                dy = dy + height + self.border;
                if dy > jcall!(self.rectangle).getMaxY() {
                    break;
                }
            } else if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).NULL_FORM_TYPE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            } else {
                panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(formTypeFactory).UNK.clone(); java_field }).clone())));
            }
        }
        return -1;
    }
    

    // throws Exception
    pub fn processInputKey(&mut self, mut gameKeyCode: i32) -> i32 {
        let mut formTypeFactory: Option<Rc<RefCell<FormTypeFactory>>> = FormTypeFactory::getInstance();
        if { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::size(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } == 0 {
            return -1;
        }
        let mut index: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::getSelectedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).HORIZONTAL_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&self.formType, &({ let java_field = jcall!(formTypeFactory).TEMP_HORIZONTAL_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if gameKeyCode == crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone) {
                index += 1;
            } else if gameKeyCode == crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone) {
                index -= 1;
            }
        } else if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).VERTICAL_CENTER_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if gameKeyCode == crate::javax::microedition::lcdui::Canvas::Canvas_DOWN.with(Clone::clone) {
                index += 1;
            } else if gameKeyCode == crate::javax::microedition::lcdui::Canvas::Canvas_UP.with(Clone::clone) {
                index -= 1;
            }
        } else if match (&self.formType, &({ let java_field = jcall!(formTypeFactory).NULL_FORM_TYPE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(formTypeFactory).UNK.clone(); java_field }).clone())));
        }
        let mut max: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::size(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } - 1;
        if index < 0 {
            { let java_arguments = (0,); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::setSelectedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else if index > max {
            { let java_arguments = (max.clone(),); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::setSelectedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = (index.clone(),); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::setSelectedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        return -1;
    }
    

    pub fn isInForm(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> bool {
        if { let java_receiver = self.rectangleCollisionUtil.clone(); let java_arguments = (self.x.clone(), self.y - self.halfBorder, { let java_argument = jcall!(self.rectangle).getMaxX() + self.border; java_argument }, { let java_argument = jcall!(self.rectangle).getMaxY() + self.border; java_argument }, { let java_argument = jcall!(point).getX(); java_argument }, { let java_argument = jcall!(point).getY(); java_argument },); let java_result = jcall!(java_receiver).isInside(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); java_result } {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(point.clone())); java_argument }).append(ScrollSelectionForm_INSIDE_FORM.with(Clone::clone).clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ScrollSelectionForm_IS_IN_FORM.with(Clone::clone).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            return true;
        }
        return false;
    }
    

    // throws Exception
    pub fn paintItem(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 {
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn::paintXY(jcall!(item), java_arguments.0, java_arguments.1, java_arguments.2) };
        let mut width: i32 = jcall!(item).getMinimumWidth();
        let mut height: i32 = jcall!(item).getMinimumHeight();
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getButtonBasicColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).intValue(); java_argument },); jcall!(java_receiver).setColor(java_arguments.0); };
        let mut adjustedBorder: i32 = 3;
        jcall!(graphics).drawRect(x - self.halfBorder - adjustedBorder, y - self.halfBorder - adjustedBorder, width + self.border + self.adjustedExtraBorder, height + self.border + self.adjustedExtraBorder);
        return 
{ let painter = self.scrollSelectionFormFormTypeItemIndexPaintable.clone(); let kind = std::any::Any::type_id(&*jcall!(painter));
  if kind == std::any::TypeId::of::<ScrollSelectionFormHorizontalPaintable>() { self.paintItemHorizontal(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormTempHorizontalPaintable>() { self.paintItemTempHorizontal(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormVerticalPaintable>() { self.paintItemVertical(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else { jcall!(painter).paint(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) } }
;
    }
    

    // throws Exception
    pub fn paintUnselectedItem(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 {
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::getButtonBasicColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).intValue(); java_argument },); jcall!(java_receiver).setColor(java_arguments.0); };
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn::paintUnselected(jcall!(item), java_arguments.0, java_arguments.1, java_arguments.2) };
        return 
{ let painter = self.scrollSelectionFormFormTypeItemIndexPaintable.clone(); let kind = std::any::Any::type_id(&*jcall!(painter));
  if kind == std::any::TypeId::of::<ScrollSelectionFormHorizontalPaintable>() { self.paintItemHorizontal(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormTempHorizontalPaintable>() { self.paintItemTempHorizontal(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else if kind == std::any::TypeId::of::<ScrollSelectionFormVerticalPaintable>() { self.paintItemVertical(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) }
  else { jcall!(painter).paint(graphics.clone(), index.clone(), item.clone(), x.clone(), y.clone()) } }
;
    }
    

    pub fn getDiffX(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 {
        return 0;
    }
    

    pub fn getDx(&mut self) -> i32 {
        return self.x.clone();
    }
    

    pub fn getDy(&mut self) -> i32 {
        return self.y.clone();
    }
    

    pub fn setButtonBasicColor(&mut self, mut buttonBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        self.buttonBasicColor = buttonBasicColor.clone();
    }
    

    pub fn getButtonBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.buttonBasicColor.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PaintableForm::default_struct(),
            rectangleCollisionUtil: None,
            border: 0,
            halfBorder: 0,
            buttonBasicColor: None,
            scrollSelectionFormFormTypeItemIndexPaintable: None,
            formTypeItemIndexDx: None,
            paintable: None,
            adjustedExtraBorder: 0,
        }
    }
}
impl std::ops::Deref for ScrollSelectionForm {
    type Target = PaintableForm;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ScrollSelectionForm {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait ScrollSelectionFormDyn: crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn {
    fn as_ScrollSelectionForm(&self) -> &ScrollSelectionForm;
    fn as_ScrollSelectionForm_mut(&mut self) -> &mut ScrollSelectionForm;
    fn paintItemHorizontal(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 { ScrollSelectionForm::paintItemHorizontal(self.as_ScrollSelectionForm_mut(), graphics, index, item, x, y) }
    fn paintItemVertical(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 { ScrollSelectionForm::paintItemVertical(self.as_ScrollSelectionForm_mut(), graphics, index, item, x, y) }
    fn paintItemTempHorizontal(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 { ScrollSelectionForm::paintItemTempHorizontal(self.as_ScrollSelectionForm_mut(), graphics, index, item, x, y) }
    fn getSelectedIndexForPointHorizontalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 { ScrollSelectionForm::getSelectedIndexForPointHorizontalDx(self.as_ScrollSelectionForm_mut(), index, item, dx, dy) }
    fn getSelectedIndexForPointVerticalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 { ScrollSelectionForm::getSelectedIndexForPointVerticalDx(self.as_ScrollSelectionForm_mut(), index, item, dx, dy) }
    fn getSelectedIndexForPointTempHorizontalDx(&mut self, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 { ScrollSelectionForm::getSelectedIndexForPointTempHorizontalDx(self.as_ScrollSelectionForm_mut(), index, item, dx, dy) }
    fn getSelectedItem(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>> { ScrollSelectionForm::getSelectedItem(self.as_ScrollSelectionForm_mut(), point) }
    fn getItemIndex(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 { ScrollSelectionForm::getItemIndex(self.as_ScrollSelectionForm_mut(), item) }
    fn getStartIndex(&mut self) -> i32 { ScrollSelectionForm::getStartIndex(self.as_ScrollSelectionForm_mut()) }
    fn getSelectedIndexForPoint(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> i32 { ScrollSelectionForm::getSelectedIndexForPoint(self.as_ScrollSelectionForm_mut(), point) }
    fn processInputKey(&mut self, mut gameKeyCode: i32) -> i32 { ScrollSelectionForm::processInputKey(self.as_ScrollSelectionForm_mut(), gameKeyCode) }
    fn isInForm(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> bool { ScrollSelectionForm::isInForm(self.as_ScrollSelectionForm_mut(), point) }
    fn paintItem(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 { ScrollSelectionForm::paintItem(self.as_ScrollSelectionForm_mut(), graphics, index, item, x, y) }
    fn paintUnselectedItem(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut x: i32, mut y: i32) -> i32 { ScrollSelectionForm::paintUnselectedItem(self.as_ScrollSelectionForm_mut(), graphics, index, item, x, y) }
    fn getDiffX(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 { ScrollSelectionForm::getDiffX(self.as_ScrollSelectionForm_mut(), item) }
    fn getDx(&mut self) -> i32 { ScrollSelectionForm::getDx(self.as_ScrollSelectionForm_mut()) }
    fn getDy(&mut self) -> i32 { ScrollSelectionForm::getDy(self.as_ScrollSelectionForm_mut()) }
    fn setButtonBasicColor(&mut self, mut buttonBasicColor: Option<Rc<RefCell<BasicColor>>>) { ScrollSelectionForm::setButtonBasicColor(self.as_ScrollSelectionForm_mut(), buttonBasicColor) }
    fn getButtonBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> { ScrollSelectionForm::getButtonBasicColor(self.as_ScrollSelectionForm_mut()) }
}
impl ScrollSelectionFormDyn for ScrollSelectionForm {
    fn as_ScrollSelectionForm(&self) -> &ScrollSelectionForm { self }
    fn as_ScrollSelectionForm_mut(&mut self) -> &mut ScrollSelectionForm { self }
}

impl crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn for ScrollSelectionForm {
    fn as_PaintableForm(&self) -> &crate::org::allbinary::graphics::form::PaintableForm::PaintableForm { &self.base }
    fn as_PaintableForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::PaintableForm::PaintableForm { &mut self.base }
    fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut formType: Option<Rc<RefCell<FormType>>>) { Self::init(self, rectangle, formType) }
}
impl crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn for ScrollSelectionForm {
    fn as_ABCustomForm(&self) -> &crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &self.base.base }
    fn as_ABCustomForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for ScrollSelectionForm {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base.base.base.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base.base.base.base.base }
}
impl crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn for ScrollSelectionForm {
    fn as_CustomDisplayable(&self) -> &crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &self.base.base.base.base.base }
    fn as_CustomDisplayable_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &mut self.base.base.base.base.base }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::form::PaintableForm::PaintableForm::getWidth(crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn::as_PaintableForm_mut(self)) }
    fn hideNotify(&mut self) { crate::org::microemu::graphics::form::CustomForm::CustomForm::hideNotify(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomForm::CustomForm::keyPressed(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomScreen::CustomScreen::keyRepeated(crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn::as_CustomScreen_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::CustomForm::CustomFormDyn for ScrollSelectionForm {
    fn as_CustomForm(&self) -> &crate::org::microemu::graphics::form::CustomForm::CustomForm { &self.base.base.base }
    fn as_CustomForm_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomForm::CustomForm { &mut self.base.base.base }
    fn append(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 { Self::append(self, item) }
}
impl crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn for ScrollSelectionForm {
    fn as_CustomScreen(&self) -> &crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &self.base.base.base.base }
    fn as_CustomScreen_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &mut self.base.base.base.base }
    fn traverse(&mut self, p1: i32, p2: i32, p3: i32) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::traverse(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1, p2, p3) }
    fn paintContent(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::paintContent(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for ScrollSelectionForm {
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::microemu::graphics::form::CustomScreen::CustomScreen::paint(crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn::as_CustomScreen_mut(self), p1) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


